use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percent(u8);

impl Percent {
    pub fn value(self) -> u8 {
        self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PercentError {
    BelowZero(i64),
    AboveHundred(i64),
}

impl fmt::Display for PercentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PercentError::BelowZero(s) => write!(f, "значение {} меньше 0", s),
            PercentError::AboveHundred(s) => write!(f, "значение {} больше 100", s),
        }
    }
}

impl TryFrom<i64> for Percent {
    type Error = PercentError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            x if x < 0 => Err(PercentError::BelowZero(value)),
            x if x > 100 => Err(PercentError::AboveHundred(value)),
            _ => Ok(Percent(value as u8)),
        }
    }
}
