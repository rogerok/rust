pub struct Pair<A, B> {
    pub first: A,
    pub second: B,
}

impl<A, B> Pair<A, B> {
    pub fn new(first: A, second: B) -> Self {
        Pair { first, second }
    }

    pub fn swap(self) -> Pair<B, A> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }

    pub fn map_first<C>(self, f: fn(A) -> C) -> Pair<C, B> {
        Pair {
            first: f(self.first),
            second: self.second,
        }
    }

    pub fn map_second<C>(self, f: fn(B) -> C) -> Pair<A, C> {
        Pair {
            first: self.first,
            second: f(self.second),
        }
    }
}

impl<T: PartialOrd> Pair<T, T> {
    pub fn ordered(self) -> Pair<T, T> {
        if self.first > self.second {
            return self.swap();
        }

        self
    }
}
