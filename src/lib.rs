//! Shuffles without two equal neighbors: songs without the same artist twice in a row, questions
//! without the same topic, trials of an experiment without the same condition. Every order that
//! is valid is equally likely.
//!
//! [`shuffle`] does it, and [`Shuffle`] has more options.

mod big;
mod chance;
mod count;

use chance::{below, choose};
use count::{Counter, Step};
use rand_core::Rng;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// Why there is no order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// One of the groups is too large, and some of its items have to be together.
    Impossible {
        /// The position of its first item.
        first: usize,
        /// How many items it has.
        count: usize,
        /// The smallest [`max_run`](Shuffle::max_run) with an order.
        max_run: usize,
    },
    /// It would take too long. It can happen from some 40,000 items in 10 groups, or 700 items in 4
    /// groups if two can be together. With many small groups there can be many more. Just below the
    /// limit, an order can take from 2 to 30 seconds.
    TooLarge,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Impossible {
                first,
                count,
                max_run,
            } => {
                write!(
                    f,
                    "the group of item {first} has {count} items, so at least {max_run} of them have to be in a row"
                )
            }
            Self::TooLarge => f.write_str("there are too many items to count their orders"),
        }
    }
}

impl std::error::Error for Error {}

/// Shuffles the items, and never leaves two of the same group together.
///
/// ```
/// let mut songs = [("Bach", "Air"), ("Bach", "Badinerie"), ("Satie", "Gnossienne No. 1")];
///
/// spaced::shuffle(&mut songs, |song| song.0, &mut rand::rng())?;
///
/// // There is only one way, with any of the two of Bach at the start.
/// assert_eq!(songs.map(|song| song.0), ["Bach", "Satie", "Bach"]);
/// # Ok::<(), spaced::Error>(())
/// ```
///
/// # Errors
///
/// If there is no order like that, or there are too many items. Then they stay as they are.
pub fn shuffle<T, K: Eq + Hash, R: Rng + ?Sized>(
    items: &mut [T],
    group: impl Fn(&T) -> K,
    rng: &mut R,
) -> Result<(), Error> {
    Shuffle::new().shuffle(items, group, rng)
}

/// The same as [`shuffle`], with more options.
#[derive(Debug, Clone, Copy)]
pub struct Shuffle {
    max_run: usize,
}

impl Default for Shuffle {
    fn default() -> Self {
        Self::new()
    }
}

impl Shuffle {
    /// Never two of the same group together.
    #[must_use]
    pub const fn new() -> Self {
        Self { max_run: 1 }
    }

    /// How many of the same group can be together.
    #[must_use]
    pub const fn max_run(mut self, items: usize) -> Self {
        self.max_run = items;
        self
    }

    /// Shuffles the items.
    ///
    /// # Errors
    ///
    /// If there is no order like that, or there are too many items. Then they stay as they are.
    pub fn shuffle<T, K: Eq + Hash, R: Rng + ?Sized>(
        &self,
        items: &mut [T],
        group: impl Fn(&T) -> K,
        rng: &mut R,
    ) -> Result<(), Error> {
        let mut order = self.order(items.iter().map(group), rng)?;
        for start in 0..order.len() {
            // Each position has the number of the item that goes there.
            let mut now = start;
            while order[now] != start {
                let from = std::mem::replace(&mut order[now], now);
                items.swap(now, from);
                now = from;
            }
            order[now] = now;
        }
        Ok(())
    }

    /// The new order, from the group of each item. It is useful if the group is not easy to copy,
    /// or to keep the items where they are.
    ///
    /// ```
    /// let names = vec![String::from("Ana"), String::from("Ana"), String::from("Luis")];
    ///
    /// let order = spaced::Shuffle::new().order(&names, &mut rand::rng())?;
    ///
    /// // The second one to go is the third name.
    /// assert_eq!(order[1], 2);
    /// # Ok::<(), spaced::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// If there is no order like that, or there are too many items.
    pub fn order<K: Eq + Hash, R: Rng + ?Sized>(
        &self,
        groups: impl IntoIterator<Item = K>,
        rng: &mut R,
    ) -> Result<Vec<usize>, Error> {
        let mut numbers = HashMap::new();
        let mut items: Vec<Vec<usize>> = Vec::new();
        for (index, group) in groups.into_iter().enumerate() {
            let number = *numbers.entry(group).or_insert(items.len());
            if number == items.len() {
                items.push(Vec::new());
            }
            items[number].push(index);
        }
        let total = items.iter().map(Vec::len).sum::<usize>();
        if let Some(largest) = items.iter().max_by_key(|group| group.len()) {
            let max_run = largest.len().div_ceil(total - largest.len() + 1);
            if max_run > self.max_run {
                return Err(Error::Impossible {
                    first: largest[0],
                    count: largest.len(),
                    max_run,
                });
            }
        }
        // It is faster with the small ones first, and the ones with an item are just shuffled.
        items.sort_by_key(Vec::len);
        let alone = items.partition_point(|group| group.len() == 1);
        let sizes: Vec<usize> = items[alone..].iter().map(Vec::len).collect();
        let counter = Counter::new(alone, &sizes, self.max_run);
        let (tries, work) = (self.tries(total, &sizes), counter.work());
        let can_count = work <= LIMIT;
        if !can_count && tries > LIMIT / 5.0 {
            return Err(Error::TooLarge);
        }
        if tries < work {
            // If the groups are large, it can need many more tries than that, so it has an end.
            let steps = if can_count { work } else { 4.0 * LIMIT };
            if let Some(order) = self.repeat(&items, steps, rng) {
                return Ok(order);
            }
        }
        if can_count {
            Ok(count(items, counter, rng))
        } else {
            Err(Error::TooLarge)
        }
    }

    /// How many items have to be shuffled until there is a valid order, more or less. The runs that
    /// are too long are almost as the events of a Poisson distribution.
    #[allow(clippy::cast_precision_loss)]
    fn tries(self, total: usize, sizes: &[usize]) -> f64 {
        let large = sizes.iter().filter(|size| **size > self.max_run);
        let chance = |size: &usize| {
            (0..=self.max_run)
                .map(|item| (size - item) as f64 / (total - item) as f64)
                .product::<f64>()
        };
        let bad = total as f64 * large.map(chance).sum::<f64>();
        // It stops at the first one.
        total as f64 / bad.max(1.0) * bad.exp()
    }

    /// Shuffles as usual until there is a valid order, which is as likely as any other one. All of
    /// them take the same steps, so it does not matter if they end before.
    #[allow(clippy::cast_precision_loss)]
    fn repeat<R: Rng + ?Sized>(
        self,
        items: &[Vec<usize>],
        steps: f64,
        rng: &mut R,
    ) -> Option<Vec<usize>> {
        let items = items.iter().enumerate();
        let mut order: Vec<(usize, usize)> = items
            .flat_map(|(group, items)| items.iter().map(move |item| (group, *item)))
            .collect();
        let (mut index, mut run, mut done) = (0, 0, 0.0);
        while index < order.len() {
            let other = index + below(order.len() - index, rng);
            order.swap(index, other);
            run = if index > 0 && order[index - 1].0 == order[index].0 {
                run + 1
            } else {
                1
            };
            index += 1;
            if run > self.max_run {
                done += index as f64;
                index = 0;
                if done > steps {
                    return None;
                }
            }
        }
        Some(order.into_iter().map(|(_, item)| item).collect())
    }
}

/// How many sums or items there can be, which is from 2 to 30 seconds.
const LIMIT: f64 = 1e9;

/// Counts the orders, and chooses one.
fn count<R: Rng + ?Sized>(
    mut items: Vec<Vec<usize>>,
    mut counter: Counter,
    rng: &mut R,
) -> Vec<usize> {
    for group in &mut items {
        let all = group.len();
        choose(group, all, rng);
    }
    // The group and the length of each run.
    let mut runs: Vec<(usize, usize)> = (0..counter.alone).map(|group| (group, 1)).collect();
    choose(&mut runs, counter.alone, rng);
    for (group, step) in (counter.alone..).zip(counter.steps(rng)) {
        let lengths = counter.lengths(items[group].len(), step.runs, rng);
        runs = insert(&runs, group, step, &lengths, rng);
    }
    let take = |(group, length): (usize, usize)| {
        let left = items[group].len() - length;
        items[group].split_off(left)
    };
    runs.into_iter().flat_map(take).collect()
}

/// Puts a group between the others.
fn insert<R: Rng + ?Sized>(
    old: &[(usize, usize)],
    group: usize,
    step: Step,
    lengths: &[usize],
    rng: &mut R,
) -> Vec<(usize, usize)> {
    let is_open =
        |place: &usize| *place > 0 && *place < old.len() && old[place - 1].0 == old[*place].0;
    let (mut open, mut free): (Vec<usize>, Vec<usize>) = (0..=old.len()).partition(is_open);
    choose(&mut open, step.open, rng);
    choose(&mut free, step.blocks - step.open, rng);
    let mut is_place = vec![false; old.len() + 1];
    for place in open[..step.open]
        .iter()
        .chain(&free[..step.blocks - step.open])
    {
        is_place[*place] = true;
    }
    // After which runs a block ends.
    let mut cuts: Vec<usize> = (1..step.runs).collect();
    choose(&mut cuts, step.blocks - 1, rng);
    let mut ends = vec![false; step.runs];
    for cut in &cuts[..step.blocks - 1] {
        ends[cut - 1] = true;
    }
    let mut new = Vec::with_capacity(old.len() + step.runs);
    let mut left = lengths.iter().zip(ends);
    for (place, is_place) in is_place.into_iter().enumerate() {
        if is_place {
            for (length, is_end) in left.by_ref() {
                new.push((group, *length));
                if is_end {
                    break;
                }
            }
        }
        new.extend(old.get(place));
    }
    new
}

#[cfg(test)]
mod tests;
