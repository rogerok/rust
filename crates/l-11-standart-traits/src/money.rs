use std::iter::Sum;
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    pub kopecks: u64,
}

impl Money {
    pub fn new(kopecks: u64) -> Self {
        Money { kopecks }
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, rhs: Money) -> Money {
        Money::new(self.kopecks + rhs.kopecks)
    }
}

impl AddAssign for Money {
    fn add_assign(&mut self, rhs: Money) {
        self.kopecks += rhs.kopecks
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        let mut accum = Money::new(0);

        for m in iter {
            accum += m;
        }

        accum
    }
}
