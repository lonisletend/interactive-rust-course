pub fn longest_or_default<'a>(a: &'a str, b: &'a str, default: &'a str) -> &'a str {
    if a.is_empty() && b.is_empty() {
        return default;
    }
    if a.chars().count() >= b.chars().count() {
        a
    } else {
        b
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct KeyValue<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

pub fn parse_header(line: &str) -> Option<KeyValue<'_>> {
    let (key, value) = line.split_once(':')?;
    let key = key.trim();
    let value = value.trim();
    if key.is_empty() {
        return None;
    }
    Some(KeyValue { key, value })
}

pub fn key_if_matches<'a>(kv: &KeyValue<'a>, expected_prefix: &str) -> Option<&'a str> {
    kv.key.starts_with(expected_prefix).then_some(kv.key)
}

pub fn apply_to_normalized<F>(input: &str, f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let normalized = input.trim().to_lowercase();
    f(&normalized).to_string()
}

pub fn lines_matching<'a>(
    text: &'a str,
    needle: &str,
) -> impl Iterator<Item = &'a str> + use<'a> {
    let owned_needle = needle.to_owned();
    text.lines().filter(move |line| line.contains(&owned_needle))
}
