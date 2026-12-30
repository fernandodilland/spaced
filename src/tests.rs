//! That all the valid orders come out, and with the same chance, in the two ways.

#![allow(clippy::cast_precision_loss)]

use super::*;
use crate::big::Big;
use rand::{SeedableRng, rngs::StdRng};

/// The total from the table, against whole numbers in Python with another formula, which is of
/// inclusion and exclusion. After the sizes and `max_run`, the total is the third number times 2^256
/// as many times as the fourth one says.
#[allow(clippy::unreadable_literal)]
const TOTALS: &[(&[usize], usize, f64, i32)] = &[
    (
        &[10, 10, 10, 10, 10, 10, 10, 10, 10, 10],
        1,
        163029667941.66544,
        1,
    ),
    (
        &[4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4],
        1,
        3.61416781451435e-29,
        1,
    ),
    (&[20, 20, 20, 20], 1, 7.707859311742942e+35, 0),
    (&[20, 20, 20, 20], 2, 4.1397491166399075e-34, 1),
    (&[1, 1, 1, 1, 1, 1, 1, 2, 3, 5, 9], 1, 947558985120.0, 0),
    (&[1, 1, 1, 4, 8, 15], 2, 921865476240.0, 0),
    (&[30, 31, 32], 1, 3.532830402277156e+26, 0),
    (&[30, 31, 32], 2, 5.730112459923804e-39, 1),
    (
        &[
            2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
            2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
        ],
        1,
        2.0549726714825525e+29,
        1,
    ),
    (&[12, 12, 12, 12, 12, 12, 12, 12], 3, 2792.1768040095412, 1),
    (&[3, 40, 41], 4, 2.1326401189110356e+27, 0),
    (&[60, 60], 1, 2.0, 0),
    (&[100, 99], 1, 1.0, 0),
    (
        &[
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
            1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 51,
        ],
        1,
        1.0,
        0,
    ),
    (&[1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 33], 3, 1.0, 0),
    (&[1, 2, 8, 12, 15, 17], 1, 3.842713189359407e+26, 0),
    (&[8, 12, 16], 3, 328505926819867.0, 0),
    (&[1, 7, 8], 3, 58548.0, 0),
    (&[3, 5, 6, 6, 13, 15], 1, 4.960877804494753e+25, 0),
    (&[1, 1, 7, 7], 1, 492.0, 0),
    (&[7, 10, 11, 18], 1, 2.8009163214157165e+17, 0),
    (&[1, 7, 10, 13], 2, 5647862604708.0, 0),
    (&[1, 3, 5, 6, 9, 10, 11, 11], 1, 1.1846261481568806e+38, 0),
    (&[6, 10, 11, 12, 16, 16], 3, 2.5374413424670915e-28, 1),
    (&[1, 2, 9, 12], 3, 695824260.0, 0),
    (&[14, 18], 2, 654066.0, 0),
    (&[1, 2, 4, 6, 7, 8, 15, 15], 2, 3.153534405559794e-37, 1),
    (&[2, 4, 9, 10, 12, 15, 17], 3, 7.8032215398027e-29, 1),
    (&[7, 11, 17], 5, 122910939430650.0, 0),
    (&[3, 5, 9, 10, 11, 11, 18], 2, 6.0825140598134764e-30, 1),
    (&[3, 5, 10, 16], 1, 667416750.0, 0),
    (&[3, 18], 3, 0.0, 0),
    (&[8, 12], 2, 1391.0, 0),
    (&[2, 2, 5, 5, 5, 7, 11, 14, 16], 3, 9.886190459182608e-26, 1),
    (&[6, 12, 14], 1, 7333612.0, 0),
    (&[10, 14], 1, 0.0, 0),
    (
        &[6, 9, 10, 11, 15, 16, 16, 16, 17],
        3,
        1.5793634794085972e+24,
        1,
    ),
    (&[4, 6, 13, 18], 3, 1.6081517278638533e+19, 0),
    (&[3, 6, 9, 16, 17, 17, 18], 2, 9.762643830995215e-16, 1),
    (&[2, 10, 12], 2, 6864378.0, 0),
];

#[test]
fn totals() {
    for (sizes, max_run, value, power) in TOTALS {
        let alone = sizes.iter().filter(|size| **size == 1).count();
        let total = Counter::new(alone, &sizes[alone..], *max_run).total();
        let real = (0..*power).fold(Big::ONE.times(*value), |real, _| {
            real.times(2.0_f64.powi(128)).times(2.0_f64.powi(128))
        });
        if *value == 0.0 {
            assert!(total.is_zero(), "{sizes:?} {max_run}");
        } else {
            let ratio = total.over(real);
            assert!(
                ratio.is_over(Big::ONE.times(1.0 - 1e-13)),
                "{sizes:?} {max_run}: {total:?}"
            );
            assert!(
                Big::ONE.times(1.0 + 1e-13).is_over(ratio),
                "{sizes:?} {max_run}: {total:?}"
            );
        }
    }
}

/// Only one of each 6,906,900 orders is valid here.
#[test]
fn it_does_not_try_forever() {
    let mut sizes = [1; 10];
    sizes[9] = 19;
    let items = items(&sizes);
    let shuffle = Shuffle::new().max_run(2);
    assert_eq!(
        shuffle.repeat(&items, 1000.0, &mut StdRng::seed_from_u64(1)),
        None
    );
    let groups = (0..28_usize).map(|item| item.min(9));
    assert!(shuffle.order(groups, &mut StdRng::seed_from_u64(1)).is_ok());
}

#[test]
fn which_one_is_larger() {
    let two = |power: i32| {
        (0..power.abs()).fold(Big::ONE, |big, _| {
            big.times(if power > 0 { 2.0 } else { 0.5 })
        })
    };
    let powers = [
        -600, -300, -129, -128, -1, 0, 1, 127, 128, 129, 255, 256, 257, 900,
    ];
    for (index, power) in powers.into_iter().enumerate() {
        assert!(two(power).is_over(Big::ZERO) && !Big::ZERO.is_over(two(power)));
        assert!(!two(power).is_over(two(power)));
        for less in &powers[..index] {
            assert!(
                two(power).is_over(two(*less)) && !two(*less).is_over(two(power)),
                "{power} {less}"
            );
        }
    }
}

fn items(sizes: &[usize]) -> Vec<Vec<usize>> {
    let mut next = 0..;
    sizes
        .iter()
        .map(|size| next.by_ref().take(*size).collect())
        .collect()
}

/// All the orders of the groups without a run that is too long.
fn valid(left: &mut [usize], max_run: usize, now: &mut Vec<usize>, all: &mut Vec<Vec<usize>>) {
    if left.iter().all(|left| *left == 0) {
        all.push(now.clone());
    }
    for group in 0..left.len() {
        let run = now
            .iter()
            .rev()
            .take_while(|other| **other == group)
            .count();
        if left[group] > 0 && run < max_run {
            left[group] -= 1;
            now.push(group);
            valid(left, max_run, now, all);
            now.pop();
            left[group] += 1;
        }
    }
}

fn groups(order: &[usize], items: &[Vec<usize>]) -> Vec<usize> {
    order
        .iter()
        .map(|item| items.iter().position(|group| group.contains(item)).unwrap())
        .collect()
}

/// With the test of χ². With other seeds, it would fail 1 of each 30,000 times.
fn assert_equal(seen: &HashMap<Vec<usize>, u32>, all: usize, times: u32) {
    let expected = f64::from(times);
    let square: f64 = seen
        .values()
        .map(|count| (f64::from(*count) - expected).powi(2) / expected)
        .sum();
    let square = square + (all - seen.len()) as f64 * expected;
    let free = all as f64 - 1.0;
    // It is almost normal: E. Wilson and M. Hilferty, 1931.
    let normal = ((square / free).cbrt() - 1.0 + 2.0 / (9.0 * free)) / (2.0 / (9.0 * free)).sqrt();
    assert!(normal < 4.0, "{square} with {free}");
}

#[test]
fn all_the_orders_and_equally_likely() {
    let mut rng = StdRng::seed_from_u64(5);
    let cases: [(&[usize], usize); 9] = [
        (&[2, 2, 2], 1),
        (&[1, 2, 3], 1),
        (&[1, 1, 2, 2], 1),
        (&[1, 1, 1, 4], 1),
        (&[2, 3, 3], 1),
        (&[2, 5], 2),
        (&[4, 4], 3),
        (&[2, 3, 3], 2),
        (&[1, 1, 5], 3),
    ];
    for (sizes, max_run) in cases {
        let mut all = Vec::new();
        valid(&mut sizes.to_vec(), max_run, &mut Vec::new(), &mut all);
        let items = items(sizes);
        let alone = sizes.iter().filter(|size| **size == 1).count();
        for is_count in [true, false] {
            let mut seen = HashMap::new();
            for _ in 0..40 * all.len() {
                let order = if is_count {
                    count(
                        items.clone(),
                        Counter::new(alone, &sizes[alone..], max_run),
                        &mut rng,
                    )
                } else {
                    Shuffle::new()
                        .max_run(max_run)
                        .repeat(&items, f64::INFINITY, &mut rng)
                        .unwrap()
                };
                *seen.entry(groups(&order, &items)).or_default() += 1;
            }
            assert!(seen.keys().all(|order| all.contains(order)));
            assert_equal(&seen, all.len(), 40);
        }
    }
}

/// The items of a group have to be shuffled too.
#[test]
fn all_the_orders_of_the_items() {
    let mut rng = StdRng::seed_from_u64(6);
    let (items, sizes) = (items(&[1, 2, 3]), [2, 3]);
    for is_count in [true, false] {
        let mut seen = HashMap::new();
        // There are 10 orders of the groups, and 2 and 6 of the items of the last ones.
        for _ in 0..12_000 {
            let order = if is_count {
                count(items.clone(), Counter::new(1, &sizes, 1), &mut rng)
            } else {
                Shuffle::new()
                    .repeat(&items, f64::INFINITY, &mut rng)
                    .unwrap()
            };
            *seen.entry(order).or_default() += 1;
        }
        assert_equal(&seen, 120, 100);
    }
}

/// How often the first item and the third one are of the same group, how often the first two are,
/// and how often the first one is of the last group. The chances are from Python, with whole
/// numbers, from left to right.
#[test]
fn chances_with_more_items() {
    let cases: [(&[usize], usize, [f64; 3]); 7] = [
        // Here the total has 163 bits.
        (&[8; 8], 1, [0.124_993_967_366_041_85, 0.0, 0.125]),
        (&[5; 6], 1, [0.159_944_838_091_144_26, 0.0, 1.0 / 6.0]),
        (
            &[3, 4, 6, 9],
            1,
            [0.461_395_859_370_509_8, 0.0, 0.558_233_870_849_594_2],
        ),
        (
            &[2, 2, 3, 3, 4, 12],
            1,
            [0.639_976_963_069_907_6, 0.0, 0.773_905_604_939_189_9],
        ),
        (
            &[6; 4],
            2,
            [0.188_643_496_812_477_16, 0.185_506_913_445_828_92, 0.25],
        ),
        (
            &[2, 5, 8, 11],
            2,
            [
                0.245_761_980_708_113_78,
                0.251_499_691_562_416_47,
                0.479_929_829_107_224,
            ],
        ),
        (
            &[7, 7, 9],
            3,
            [
                0.229_217_586_798_827_9,
                0.294_238_158_878_167_1,
                0.403_982_969_972_805_36,
            ],
        ),
    ];
    let mut rng = StdRng::seed_from_u64(7);
    for (sizes, max_run, chances) in cases {
        let items = items(sizes);
        let mut seen = [0_u32; 3];
        for _ in 0..8000 {
            let order = count(items.clone(), Counter::new(0, sizes, max_run), &mut rng);
            let first = groups(&order[..3], &items);
            seen[0] += u32::from(first[0] == first[2] && first[0] != first[1]);
            seen[1] += u32::from(first[0] == first[1]);
            seen[2] += u32::from(first[0] == sizes.len() - 1);
        }
        for (seen, chance) in seen.into_iter().zip(chances) {
            let error = (chance * (1.0 - chance) / 8000.0).sqrt();
            assert!(
                (f64::from(seen) / 8000.0 - chance).abs() <= 4.0 * error,
                "{sizes:?}: {seen} of {chance}"
            );
        }
    }
}
