pub mod discont;
pub mod money;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seconds(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Minutes(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hours(pub u64);

impl From<Minutes> for Seconds {
    fn from(m: Minutes) -> Seconds {
        Seconds(m.0 * 60)
    }
}

impl From<Hours> for Minutes {
    fn from(h: Hours) -> Minutes {
        Minutes(h.0 * 60)
    }
}

impl From<Hours> for Seconds {
    fn from(h: Hours) -> Seconds {
        Seconds(h.0 * 60 * 60)
    }
}
