//! Summary statistics.

/// Summary of a list of numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stats {
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub mean: f64,
    /// The middle value, or the mean of the two middle values.
    pub median: f64,
    /// Sample standard deviation (dividing by `count - 1`); 0 for one value.
    pub stddev: f64,
}

/// Statistics of `values`, or `None` if it is empty. Values are finite.
#[must_use]
pub fn summarize(values: &[f64]) -> Option<Stats> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    let mean = sorted.iter().sum::<f64>() / n as f64;
    let median = if n % 2 == 1 {
        sorted[n / 2]
    } else {
        f64::midpoint(sorted[n / 2 - 1], sorted[n / 2])
    };
    let stddev = if n < 2 {
        0.0
    } else {
        let ss: f64 = sorted.iter().map(|v| (v - mean).powi(2)).sum();
        (ss / (n - 1) as f64).sqrt()
    };
    Some(Stats {
        count: n,
        min: sorted[0],
        max: sorted[n - 1],
        mean,
        median,
        stddev,
    })
}
