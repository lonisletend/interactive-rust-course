pub fn unicode_and_byte_len(s: &str) -> (usize, usize) {
    (s.chars().count(), s.len())
}

pub fn rect_stats(dims: (u32, u32)) -> (u32, u32, bool) {
    let (width, height) = dims;
    let area = width * height;
    let perimeter = 2 * (width + height);
    let is_square = width == height && width > 0;
    (area, perimeter, is_square)
}

pub fn prefix_sum_4(arr: [i32; 4]) -> [i32; 4] {
    let mut out = [0; 4];
    let mut running = 0;
    for (i, val) in arr.iter().enumerate() {
        running += val;
        out[i] = running;
    }
    out
}

pub fn sum_inclusive_evens(start: i32, end: i32) -> i32 {
    let mut total = 0;
    for n in start..=end {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
}

pub mod score {
    pub fn clamp_percent(raw: i32) -> u8 {
        raw.clamp(0, 100) as u8
    }
}

pub fn format_badge(name: &str, raw_score: i32) -> String {
    let pct = score::clamp_percent(raw_score);
    format!("[{name}] {pct}%")
}
