#[derive(Debug, Clone)]
pub struct RangeStep {
    current: i64,
    end: i64,
    step: i64,
    done: bool,
}

impl RangeStep {
    pub fn new(start: i64, end: i64, step: i64) -> Option<Self> {
        if step <= 0 {
            return None;
        }
        Some(Self {
            current: start,
            end,
            step,
            done: start >= end,
        })
    }
}

impl Iterator for RangeStep {
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done || self.current >= self.end {
            self.done = true;
            return None;
        }

        let item = self.current;
        match self.current.checked_add(self.step) {
            Some(next_val) => self.current = next_val,
            None => self.done = true,
        }
        Some(item)
    }
}

pub fn apply_with_index<T, U, F>(items: &[T], mut f: F) -> Vec<U>
where
    F: FnMut(usize, &T) -> U,
{
    items
        .iter()
        .enumerate()
        .map(|(idx, item)| f(idx, item))
        .collect()
}

pub fn run_once_and_tag<F, R>(label: &str, f: F) -> (String, R)
where
    F: FnOnce() -> R,
{
    (format!("[done] {label}"), f())
}

pub fn sum_even_squares(nums: &[i64], limit: usize) -> i64 {
    nums.iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .take(limit)
        .map(|n| n * n)
        .sum()
}

pub fn parse_positive_csv(input: &str) -> Result<Vec<u32>, String> {
    input
        .split(',')
        .map(str::trim)
        .filter(|tok| !tok.is_empty())
        .map(|tok| {
            let n = tok
                .parse::<i32>()
                .map_err(|_| format!("invalid number: {tok}"))?;
            if n <= 0 {
                return Err(format!("non-positive number: {n}"));
            }
            Ok(n as u32)
        })
        .collect()
}
