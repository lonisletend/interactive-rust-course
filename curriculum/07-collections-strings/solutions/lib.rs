use std::collections::HashMap;
use std::path::PathBuf;

pub fn word_frequency(text: &str) -> HashMap<String, usize> {
    const PUNCT: &[char] = &['.', ',', '!', '?', ';', ':', '"', '\'', '(', ')'];
    let mut freq = HashMap::new();

    for raw in text.split_whitespace() {
        let cleaned = raw.trim_matches(PUNCT).to_lowercase();
        if !cleaned.is_empty() {
            *freq.entry(cleaned).or_insert(0) += 1;
        }
    }

    freq
}

pub fn safe_truncate(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => &s[..byte_idx],
        None => s,
    }
}

pub fn group_by_extension(paths: &[PathBuf]) -> HashMap<String, Vec<PathBuf>> {
    let mut grouped: HashMap<String, Vec<PathBuf>> = HashMap::new();

    for path in paths {
        let key = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .unwrap_or_else(|| String::from("<none>"));
        grouped.entry(key).or_default().push(path.clone());
    }

    grouped
}

pub fn merge_sorted_dedup(a: &[i32], b: &[i32]) -> Vec<i32> {
    let mut result = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);

    let mut push_unique = |val: i32| {
        if result.last() != Some(&val) {
            result.push(val);
        }
    };

    while i < a.len() && j < b.len() {
        if a[i] <= b[j] {
            push_unique(a[i]);
            i += 1;
        } else {
            push_unique(b[j]);
            j += 1;
        }
    }

    while i < a.len() {
        push_unique(a[i]);
        i += 1;
    }

    while j < b.len() {
        push_unique(b[j]);
        j += 1;
    }

    result
}
