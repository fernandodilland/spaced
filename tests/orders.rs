//! That the orders are valid, and when there is none.

#![allow(missing_docs)]

use proptest::prelude::*;
use rand::{SeedableRng, rngs::StdRng};
use spaced::{Error, Shuffle, shuffle};

fn longest(groups: &[u16]) -> usize {
    groups
        .chunk_by(|a, b| a == b)
        .map(<[u16]>::len)
        .max()
        .unwrap_or(0)
}

fn rng() -> StdRng {
    StdRng::seed_from_u64(3)
}

#[test]
fn borders() {
    let mut rng = rng();
    assert_eq!(shuffle(&mut [0_u16; 0], |item| *item, &mut rng), Ok(()));
    assert_eq!(
        Shuffle::new().max_run(0).order([0; 0], &mut rng),
        Ok(vec![])
    );
    assert_eq!(shuffle(&mut [7], |item| *item, &mut rng), Ok(()));
    // Two are possible with one between them, and there is only one order.
    let mut three = ["a", "a", "b"];
    shuffle(&mut three, |item| *item, &mut rng).unwrap();
    assert_eq!(three, ["a", "b", "a"]);
    // And three are not.
    let mut four = ["b", "a", "a", "a"];
    let error = shuffle(&mut four, |item| *item, &mut rng).unwrap_err();
    assert_eq!(
        error,
        Error::Impossible {
            first: 1,
            count: 3,
            max_run: 2
        }
    );
    assert_eq!(four, ["b", "a", "a", "a"]);
    assert_eq!(
        Shuffle::new().order([5, 5], &mut rng),
        Err(Error::Impossible {
            first: 0,
            count: 2,
            max_run: 2
        })
    );
    assert_eq!(
        Shuffle::new().max_run(0).order([5], &mut rng),
        Err(Error::Impossible {
            first: 0,
            count: 1,
            max_run: 1
        })
    );
}

#[test]
fn half_and_half() {
    // There are only two orders of the groups.
    for size in [10, 100, 1000, 5000] {
        let order = Shuffle::new()
            .order((0..2 * size).map(|item| item % 2), &mut rng())
            .unwrap();
        assert!(order.windows(2).all(|pair| pair[0] % 2 != pair[1] % 2));
    }
    // And here only one.
    let order = Shuffle::new()
        .order(
            (0..201).map(|item| if item % 2 == 0 { 0 } else { item }),
            &mut rng(),
        )
        .unwrap();
    assert!(order.iter().step_by(2).all(|item| item % 2 == 0));
}

#[test]
fn large() {
    let mut rng = rng();
    for (items, groups, max_run) in [
        (2000, 200, 1),
        (2000, 10, 1),
        (100, 4, 2),
        (100_000, 50_000, 1),
        (3000, 300, 2),
    ] {
        let order = Shuffle::new()
            .max_run(max_run)
            .order((0..items).map(|item| item % groups), &mut rng)
            .unwrap();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert!(sorted.into_iter().eq(0..items));
        assert!(
            order
                .windows(max_run + 1)
                .all(|run| run.iter().any(|item| item % groups != run[0] % groups))
        );
    }
}

/// Any order is valid.
#[test]
fn without_a_real_maximum() {
    let mut rng = rng();
    for max_run in [20_000, 20_001, usize::MAX] {
        let shuffle = Shuffle::new().max_run(max_run);
        assert_eq!(
            shuffle
                .order((0..20_000).map(|_| 1), &mut rng)
                .unwrap()
                .len(),
            20_000
        );
        assert_eq!(
            shuffle
                .order((0..40_000).map(|item| item % 2), &mut rng)
                .unwrap()
                .len(),
            40_000
        );
    }
}

#[test]
fn too_large() {
    let order = Shuffle::new().order((0..200_000).map(|item| item % 20), &mut rng());
    assert_eq!(order, Err(Error::TooLarge));
}

proptest! {
    #[test]
    fn valid_if_there_is_an_order(groups in prop::collection::vec(0_u16..5, 0..40), few in 1_u16..6, max_run in 1_usize..4, seed: u64) {
        let groups: Vec<u16> = groups.into_iter().map(|group| group.min(few)).collect();
        let mut rng = StdRng::seed_from_u64(seed);
        let largest = (0..5).map(|group| groups.iter().filter(|other| **other == group).count()).max().unwrap_or(0);
        // With the other ones there are this many places, plus one.
        let is_possible = largest <= max_run * (groups.len() - largest + 1);
        let mut items: Vec<(u16, usize)> = groups.iter().copied().zip(0..).collect();
        match Shuffle::new().max_run(max_run).shuffle(&mut items, |item| item.0, &mut rng) {
            Ok(()) => {
                prop_assert!(is_possible);
                let new: Vec<u16> = items.iter().map(|item| item.0).collect();
                prop_assert!(longest(&new) <= max_run);
                items.sort_by_key(|item| item.1);
                prop_assert!(items.into_iter().eq(groups.into_iter().zip(0..)));
            }
            Err(Error::Impossible { first, count, max_run: needed }) => {
                prop_assert!(!is_possible && count == largest && needed > max_run);
                prop_assert_eq!(groups.iter().position(|group| *group == groups[first]), Some(first));
                prop_assert!(Shuffle::new().max_run(needed).order(&groups, &mut rng).is_ok());
                prop_assert!(Shuffle::new().max_run(needed - 1).order(&groups, &mut rng).is_err());
            }
            Err(error) => prop_assert!(false, "{}", error),
        }
    }

    #[test]
    fn the_same_order_in_both_ways(groups in prop::collection::vec(0_u16..5, 0..40), seed: u64) {
        let order = Shuffle::new().max_run(3).order(&groups, &mut StdRng::seed_from_u64(seed));
        let mut items: Vec<usize> = (0..groups.len()).collect();
        let done = Shuffle::new().max_run(3).shuffle(&mut items, |item| groups[*item], &mut StdRng::seed_from_u64(seed));
        prop_assert_eq!(order.is_ok(), done.is_ok());
        if let Ok(order) = order {
            prop_assert_eq!(order, items);
        }
    }
}
