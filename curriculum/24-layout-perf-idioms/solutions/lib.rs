//! 第 24 课参考实现：内存布局优化、零拷贝 `Cow`、缓冲区复用与地道性能实践

use std::borrow::Cow;
use std::hint::black_box;
use std::time::{Duration, Instant};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactPacket {
    pub timestamp_ns: u64,
    pub seq: u32,
    pub payload_len: u32,
    pub checksum: u16,
    pub header_tag: u8,
    pub flags: u8,
    pub reserved: u8,
}

fn is_already_normalized(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return true;
    }
    if bytes[0].is_ascii_whitespace() || bytes[bytes.len() - 1].is_ascii_whitespace() {
        return false;
    }
    let mut prev_space = false;
    for &b in bytes {
        if b == b' ' {
            if prev_space {
                return false;
            }
            prev_space = true;
        } else if b.is_ascii_whitespace() {
            return false;
        } else {
            prev_space = false;
        }
    }
    true
}

pub fn normalize_whitespace(input: &str) -> Cow<'_, str> {
    if is_already_normalized(input) {
        return Cow::Borrowed(input);
    }

    let mut out = String::with_capacity(input.len());
    let mut first = true;
    for token in input.split_ascii_whitespace() {
        if !first {
            out.push(' ');
        }
        out.push_str(token);
        first = false;
    }
    Cow::Owned(out)
}

pub fn parse_kv_lines(text: &str) -> Vec<(&str, &str)> {
    let estimated = text.bytes().filter(|&b| b == b'\n').count() + 1;
    let mut result = Vec::with_capacity(estimated);

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k.trim();
        if key.is_empty() {
            continue;
        }
        result.push((key, v.trim()));
    }
    result
}

pub fn format_csv_into(rows: &[(&str, &str)], buf: &mut String) {
    buf.clear();
    let needed: usize = rows.iter().map(|(k, v)| k.len() + v.len() + 2).sum();
    buf.reserve(needed);

    for &(k, v) in rows {
        buf.push_str(k);
        buf.push(',');
        buf.push_str(v);
        buf.push('\n');
    }
}

#[derive(Debug)]
pub enum TelemetryEvent {
    Heartbeat(u64),
    Metric { name: &'static str, value: f64 },
    CrashDump(Box<[u8; 1024]>),
}

impl TelemetryEvent {
    pub fn crash_dump(data: [u8; 1024]) -> Self {
        Self::CrashDump(Box::new(data))
    }

    pub fn payload_bytes(&self) -> usize {
        match self {
            Self::Heartbeat(_) => 8,
            Self::Metric { name, .. } => name.len() + 8,
            Self::CrashDump(buf) => buf.len(),
        }
    }
}

pub fn bench_sum_squares(n: u64, iters: u32) -> (u64, Duration) {
    if iters == 0 {
        return (0, Duration::ZERO);
    }

    let start = Instant::now();
    let mut last_sum = 0_u64;
    for _ in 0..iters {
        let limit = black_box(n);
        let mut sum = 0_u64;
        for i in 0..limit {
            sum = sum.wrapping_add(i.wrapping_mul(i));
        }
        last_sum = black_box(sum);
    }
    (last_sum, start.elapsed())
}
