pub mod pair;

pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut largest = items.first()?;

    for item in items {
        if item > largest {
            largest = item
        }
    }

    Some(largest)
}

pub fn smallest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut smallest = items.first()?;

    for item in items {
        if item < smallest {
            smallest = item;
        }
    }

    Some(smallest)
}

pub fn span<T>(items: &[T]) -> Option<(T, T)>
where
    T: PartialOrd + Copy,
{
    let mut min = items.first()?;
    let mut max = items.first()?;

    for item in items {
        if item > max {
            max = item
        }

        if item < min {
            min = item
        }
    }

    Some((*min, *max))
}
