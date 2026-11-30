pub fn clamp_in_place(nums: &mut [i32], max_val: i32) -> usize {
    let mut changed = 0;
    for n in nums {
        if *n > max_val {
            *n = max_val;
            changed += 1;
        }
    }
    changed
}

pub fn split_key_value(line: &str) -> Option<(&str, &str)> {
    let (k, v) = line.split_once('=')?;
    let k = k.trim();
    if k.is_empty() {
        return None;
    }
    Some((k, v.trim()))
}

pub fn reverse_in_place<T>(slice: &mut [T]) {
    let len = slice.len();
    for i in 0..(len / 2) {
        slice.swap(i, len - 1 - i);
    }
}

pub fn longest_positive_run(nums: &[i32]) -> usize {
    let mut best = 0;
    let mut current = 0;
    for &n in nums {
        if n > 0 {
            current += 1;
            if current > best {
                best = current;
            }
        } else {
            current = 0;
        }
    }
    best
}
