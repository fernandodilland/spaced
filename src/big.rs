//! Positive numbers without a maximum. 100 songs can be in more than 10^157 orders, and an `f64`
//! ends at 10^308.

/// The value times 2^256 as many times as `power` says.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Big {
    value: f64,
    power: i32,
}

const UP: f64 = f64::from_bits((1023 + 256) << 52);
const DOWN: f64 = f64::from_bits((1023 - 256) << 52);
const LARGE: f64 = f64::from_bits((1023 + 128) << 52);
const SMALL: f64 = f64::from_bits((1023 - 128) << 52);

impl Big {
    pub(crate) const ZERO: Self = Self {
        value: 0.0,
        power: i32::MIN,
    };
    pub(crate) const ONE: Self = Self {
        value: 1.0,
        power: 0,
    };

    /// Leaves the value between 2^-128 and 2^128. One step is enough after any operation here.
    fn settle(self) -> Self {
        if self.value >= LARGE {
            Self {
                value: self.value * DOWN,
                power: self.power + 1,
            }
        } else if self.value >= SMALL {
            self
        } else if self.value > 0.0 {
            Self {
                value: self.value * UP,
                power: self.power - 1,
            }
        } else {
            Self::ZERO
        }
    }

    /// The number is not more than 2^64.
    pub(crate) fn times(self, number: f64) -> Self {
        Self {
            value: self.value * number,
            ..self
        }
        .settle()
    }

    pub(crate) fn by(self, other: Self) -> Self {
        Self {
            value: self.value * other.value,
            power: self.power.saturating_add(other.power),
        }
        .settle()
    }

    /// The other one is not 0.
    pub(crate) fn over(self, other: Self) -> Self {
        Self {
            value: self.value / other.value,
            power: self.power.saturating_sub(other.power),
        }
        .settle()
    }

    pub(crate) fn plus(self, other: Self) -> Self {
        let (large, small) = if self.power >= other.power {
            (self, other)
        } else {
            (other, self)
        };
        let value = match large.power.wrapping_sub(small.power) {
            0 => large.value + small.value,
            1 => large.value + small.value * DOWN,
            // It is less than the last digit.
            _ => large.value,
        };
        Self { value, ..large }.settle()
    }

    pub(crate) fn is_zero(self) -> bool {
        self.value == 0.0
    }

    pub(crate) fn is_over(self, other: Self) -> bool {
        (self.power, self.value) > (other.power, other.value)
    }
}
