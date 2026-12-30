//! The random numbers.

use rand_core::Rng;

/// A number from 0 to `end` - 1, all equally likely. The method of D. Lemire, "Fast random integer
/// generation in an interval", ACM Transactions on Modeling and Computer Simulation 29(1), 2019,
/// <https://doi.org/10.1145/3230636>.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn below<R: Rng + ?Sized>(end: usize, rng: &mut R) -> usize {
    let end = end as u64;
    let mut product = u128::from(rng.next_u64()) * u128::from(end);
    if (product as u64) < end {
        let extra = end.wrapping_neg() % end;
        while (product as u64) < extra {
            product = u128::from(rng.next_u64()) * u128::from(end);
        }
    }
    (product >> 64) as usize
}

/// A number between 0 and 1, without them.
#[allow(clippy::cast_precision_loss)]
pub(crate) fn unit<R: Rng + ?Sized>(rng: &mut R) -> f64 {
    ((rng.next_u64() >> 12) as f64 + 0.5) / (1_u64 << 52) as f64
}

/// Puts some of the items at the start, all the choices and their orders equally likely.
pub(crate) fn choose<T, R: Rng + ?Sized>(items: &mut [T], count: usize, rng: &mut R) {
    for index in 0..count {
        let other = index + below(items.len() - index, rng);
        items.swap(index, other);
    }
}
