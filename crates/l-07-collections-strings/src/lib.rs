pub mod btree;
pub mod dictionary;
pub mod hw;
pub mod parse_duration;
pub mod strs;

/// Сводная статистика по серии замеров.
#[derive(Debug, PartialEq)]
pub struct Stats {
    pub min: i64,
    pub max: i64,
    pub mean: f64,
    pub median: f64,
}

/// Считает сводку по замерам времени отклика.
/// Для пустого среза возвращает None.
pub fn summarize(samples: &[i64]) -> Option<Stats> {
    if samples.is_empty() {
        return None;
    }
    let mut vec = samples.to_vec();
    vec.sort();
    let is_odd = vec.len() % 2 == 1;
    let middle = vec.len() / 2;

    let median = if is_odd {
        vec.get(middle).map(|x| *x as f64)
    } else {
        vec.get(middle)
            .zip(vec.get(middle - 1))
            .map(|(a, b)| (*a as f64 + *b as f64) / 2.0)
    };

    let mean = vec.iter().map(|n| *n as f64).sum::<f64>() / vec.len() as f64;
    let min = vec.iter().copied().min();
    let max = vec.iter().copied().max();

    let stat = Stats {
        min: min?,
        max: max?,
        mean,
        median: median?,
    };

    Some(stat)
}
