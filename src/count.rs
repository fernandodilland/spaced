//! Counts the valid orders, to choose one of them.
//!
//! The groups go in one by one. A group is cut into runs, which are what can be together at the
//! end, and the runs are in blocks, which are what is together now. So, between two runs of the
//! same block there is an open place, where one of the next groups has to go. To count how many
//! orders can still come out, it is enough to know how many runs and open places there are.
//!
//! The counts of sequences without equal neighbors are from R. Eifler, K. Reid and D. Roselle,
//! "Sequences with adjacent elements unequal", Aequationes Mathematicae 6, 1971. To count first
//! and choose after, with the counts as weights, is the method of P. Flajolet, P. Zimmermann and
//! B. Van Cutsem, "A calculus for the random generation of labelled combinatorial structures",
//! Theoretical Computer Science 132, 1994.

use crate::big::Big;
use crate::chance::unit;
use rand_core::Rng;
use std::ops::RangeInclusive;

/// How a group goes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Step {
    pub(crate) runs: usize,
    pub(crate) blocks: usize,
    /// How many of the blocks go to open places.
    pub(crate) open: usize,
}

/// What there can be before a group goes in.
#[derive(Debug, Clone)]
struct Shape {
    runs: RangeInclusive<usize>,
    /// The largest number of open places, and of the other ones.
    open: usize,
    free: usize,
}

/// How many orders can come out, for each number of runs and of open places. If it is not possible
/// to have them, the number does not mean anything.
#[derive(Clone)]
struct Table {
    least: usize,
    width: usize,
    ways: Vec<Big>,
}

impl Table {
    fn new(shape: &Shape, value: Big) -> Self {
        let width = shape.open + 1;
        Self {
            least: *shape.runs.start(),
            width,
            ways: vec![value; shape.runs.clone().count() * width],
        }
    }

    fn get(&self, runs: usize, open: usize) -> Option<Big> {
        if open < self.width {
            Some(self.ways[(runs - self.least) * self.width + open])
        } else {
            None
        }
    }
}

pub(crate) struct Counter<'a> {
    /// How many items without a group there are, which are already there.
    pub(crate) alone: usize,
    /// How many items each group has.
    sizes: &'a [usize],
    max_run: usize,
    /// Before each group, and after all of them.
    shapes: Vec<Shape>,
    factorials: Vec<Big>,
    /// In how many ways can some items be cut into some runs.
    cuts: Vec<Vec<Big>>,
}

#[allow(clippy::cast_precision_loss)]
impl<'a> Counter<'a> {
    pub(crate) fn new(alone: usize, sizes: &'a [usize], max_run: usize) -> Self {
        let mut left: usize = sizes.iter().sum();
        let mut shapes = vec![Shape {
            runs: alone..=alone,
            open: 0,
            free: alone + 1,
        }];
        for (group, size) in sizes.iter().enumerate() {
            left -= size;
            let Shape { runs, open, free } = &shapes[group];
            let blocks = *size.min(&(runs.end() + 1));
            let (least, most) = (runs.start() + size.div_ceil(max_run), runs.end() + size);
            // Each group has at least a block, and each item that is left closes at most a place.
            let (open, free) = (
                (most - alone - group - 1).min(left),
                free + blocks + blocks.min(*open),
            );
            shapes.push(Shape {
                runs: least..=most,
                open,
                free,
            });
        }
        Self {
            alone,
            sizes,
            max_run,
            shapes,
            factorials: Vec::new(),
            cuts: Vec::new(),
        }
    }

    /// How many sums it takes, more or less. The memory counts too.
    pub(crate) fn work(&self) -> f64 {
        let group = |(group, size): (usize, &usize)| {
            let (shape, next) = (&self.shapes[group], &self.shapes[group + 1]);
            let rows = shape.runs.clone().count() as f64;
            let each = |blocks: usize| {
                let width = shape.open.min(shape.free) + 1;
                width as f64 * (1 + self.runs(*size, blocks, next).count()) as f64
            };
            rows * (1..=*size.min(&(shape.runs.end() + 1)))
                .map(each)
                .sum::<f64>()
        };
        let largest = self.largest() as f64;
        self.sizes.iter().enumerate().map(group).sum::<f64>()
            + largest * largest * (50.0 + self.max_run as f64)
    }

    /// The largest group that has to be cut in different ways.
    fn largest(&self) -> usize {
        if self.max_run == 1 {
            0
        } else {
            self.sizes.iter().copied().max().unwrap_or(0)
        }
    }

    /// In how many runs a group can be, if it goes in with these blocks.
    fn runs(&self, size: usize, blocks: usize, next: &Shape) -> RangeInclusive<usize> {
        blocks.max(size.div_ceil(self.max_run))..=size.min(blocks + next.open)
    }

    fn prepare(&mut self) {
        self.factorials = vec![Big::ONE];
        for number in 1..=self.shapes[self.sizes.len()].runs.end() + 1 {
            self.factorials
                .push(self.factorials[number - 1].times(number as f64));
        }
        self.cuts = vec![vec![Big::ONE]];
        for items in 1..=self.largest() {
            let ways = |runs: usize| {
                let lasts = 1..=self.max_run.min(items);
                lasts
                    .filter_map(|last| self.cuts[items - last].get(runs.wrapping_sub(1)))
                    .fold(Big::ZERO, |sum, ways| sum.plus(*ways))
            };
            self.cuts.push((0..=items).map(ways).collect());
        }
    }

    fn cuts(&self, items: usize, runs: usize) -> Big {
        if self.max_run == 1 {
            return if items == runs { Big::ONE } else { Big::ZERO };
        }
        self.cuts[items].get(runs).copied().unwrap_or(Big::ZERO)
    }

    fn choices(&self, of: usize, count: usize) -> Big {
        if count > of {
            return Big::ZERO;
        }
        self.factorials[of].over(self.factorials[count].by(self.factorials[of - count]))
    }

    /// From the table after a group goes in, to the one before.
    fn before(&self, group: usize, next: &Table) -> Table {
        let (size, shape) = (self.sizes[group], &self.shapes[group]);
        let mut table = Table::new(shape, Big::ZERO);
        // How many ways there are when some blocks are already in. For each one more, the last
        // one can be the previous one, or it can go to an open place, or to any other one.
        for blocks in (0..=size.min(shape.runs.end() + 1)).rev() {
            let weight = |runs: usize| {
                (
                    runs,
                    self.cuts(size, runs)
                        .by(self.choices(runs - 1, blocks - 1))
                        .over(self.factorials[blocks]),
                )
            };
            let weights: Vec<(usize, Big)> = if blocks == 0 {
                Vec::new()
            } else {
                self.runs(size, blocks, &self.shapes[group + 1])
                    .map(weight)
                    .collect()
            };
            for (runs, row) in shape.runs.clone().zip(table.ways.chunks_mut(table.width)) {
                let least = (runs + 1).saturating_sub(blocks + shape.free);
                let most = (runs - self.alone - group)
                    .min(shape.open)
                    .min((runs + 1).saturating_sub(blocks));
                for open in (least..=most).rev() {
                    let mut sum = row[open].times((runs + 1).saturating_sub(blocks + open) as f64);
                    if open > 0 {
                        sum = sum.plus(row[open - 1].times(open as f64));
                    }
                    for (more, weight) in &weights {
                        let Some(ways) = next.get(runs + more, open + more - blocks) else {
                            break;
                        };
                        sum = sum.plus(ways.by(*weight));
                    }
                    row[open] = sum;
                }
            }
        }
        table
    }

    /// Chooses how a group goes in, with what comes out after as weights.
    fn step<R: Rng + ?Sized>(
        &self,
        group: usize,
        now: (usize, usize),
        total: Big,
        next: &Table,
        rng: &mut R,
    ) -> Step {
        let (size, (runs, open)) = (self.sizes[group], now);
        let free = runs + 1 - open;
        let goal = total.times(unit(rng));
        let mut sum = Big::ZERO;
        let mut last = Step {
            runs: size,
            blocks: size,
            open,
        };
        for blocks in 1..=size.min(runs + 1) {
            for closed in blocks.saturating_sub(free)..=blocks.min(open) {
                let places = self
                    .choices(open, closed)
                    .by(self.choices(free, blocks - closed));
                for more in self.runs(size, blocks, &self.shapes[group + 1]) {
                    let Some(ways) = next.get(runs + more, open - closed + more - blocks) else {
                        break;
                    };
                    let ways = ways
                        .by(self.cuts(size, more))
                        .by(self.choices(more - 1, blocks - 1))
                        .by(places);
                    if ways.is_zero() {
                        continue;
                    }
                    sum = sum.plus(ways);
                    last = Step {
                        runs: more,
                        blocks,
                        open: closed,
                    };
                    if sum.is_over(goal) {
                        return last;
                    }
                }
            }
        }
        last
    }

    #[cfg(test)]
    pub(crate) fn total(&mut self) -> Big {
        self.prepare();
        let mut table = Table::new(&self.shapes[self.sizes.len()], Big::ONE);
        for group in (0..self.sizes.len()).rev() {
            table = self.before(group, &table);
        }
        table.ways[0]
    }

    /// How each group goes in, with the same chance for each of the orders. There has to be one.
    pub(crate) fn steps<R: Rng + ?Sized>(&mut self, rng: &mut R) -> Vec<Step> {
        self.prepare();
        let groups = self.sizes.len();
        // It only keeps some of the tables, and counts the ones between them again when it gets
        // there. So the memory is not the square of the items.
        let every = groups.isqrt() + 1;
        let mut table = Table::new(&self.shapes[groups], Big::ONE);
        let mut kept = vec![table.clone()];
        for group in (0..groups).rev() {
            table = self.before(group, &table);
            if group % every == 0 {
                kept.push(table.clone());
            }
        }
        let (mut runs, mut open) = (self.alone, 0);
        let mut steps = Vec::with_capacity(groups);
        let mut now = kept.pop().unwrap_or(table);
        for start in (0..groups).step_by(every) {
            let mut tables = Vec::from_iter(kept.pop());
            for group in (start + 1..groups.min(start + every)).rev() {
                tables.extend(tables.last().map(|next| self.before(group, next)));
            }
            for (group, next) in (start..).zip(tables.into_iter().rev()) {
                let step = self.step(
                    group,
                    (runs, open),
                    now.get(runs, open).unwrap_or(Big::ZERO),
                    &next,
                    rng,
                );
                runs += step.runs;
                open = open - step.open + step.runs - step.blocks;
                steps.push(step);
                now = next;
            }
        }
        steps
    }

    /// The length of each run of a group, with the same chance for all the ways to cut it.
    pub(crate) fn lengths<R: Rng + ?Sized>(
        &self,
        mut items: usize,
        runs: usize,
        rng: &mut R,
    ) -> Vec<usize> {
        let cut = |left: usize| {
            let goal = self.cuts(items, left).times(unit(rng));
            let (mut sum, mut length) = (Big::ZERO, 1);
            for next in 1..=self.max_run.min(items) {
                let ways = self.cuts(items - next, left - 1);
                if !ways.is_zero() {
                    sum = sum.plus(ways);
                    length = next;
                    if sum.is_over(goal) {
                        break;
                    }
                }
            }
            items -= length;
            length
        };
        (1..=runs).rev().map(cut).collect()
    }
}
