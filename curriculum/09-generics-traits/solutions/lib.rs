use std::cmp::Reverse;
use std::fmt;
use std::ops::Deref;

pub trait Summarize {
    fn title(&self) -> &str;

    fn summary(&self) -> String {
        format!("[摘要] {}", self.title())
    }
}

pub struct Article {
    pub headline: String,
    pub author: String,
}

pub struct Note {
    pub title: String,
}

impl Summarize for Article {
    fn title(&self) -> &str {
        &self.headline
    }

    fn summary(&self) -> String {
        format!("《{}》- {}", self.headline, self.author)
    }
}

impl Summarize for Note {
    fn title(&self) -> &str {
        &self.title
    }
}

pub fn render_all(items: &[&dyn Summarize]) -> Vec<String> {
    items.iter().map(|item| item.summary()).collect()
}

pub fn top_k<T: Ord + Clone>(items: &[T], k: usize) -> Vec<T> {
    if k == 0 || items.is_empty() {
        return Vec::new();
    }
    let mut sorted = items.to_vec();
    sorted.sort_by_key(|item| Reverse(item.clone()));
    sorted.truncate(k);
    sorted
}

#[derive(Debug, Clone, PartialEq)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub unit: String,
}

impl fmt::Display for Metric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {:.2} {}", self.name, self.value, self.unit)
    }
}

impl From<(&str, f64, &str)> for Metric {
    fn from((name, value, unit): (&str, f64, &str)) -> Self {
        Self {
            name: name.to_string(),
            value,
            unit: unit.to_string(),
        }
    }
}

pub fn count_matching_prefix<S: AsRef<str>>(items: &[S], prefix: impl AsRef<str>) -> usize {
    let prefix = prefix.as_ref();
    items
        .iter()
        .filter(|item| item.as_ref().starts_with(prefix))
        .count()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonEmptyTag(String);

impl TryFrom<&str> for NonEmptyTag {
    type Error = &'static str;

    fn try_from(raw: &str) -> Result<Self, Self::Error> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err("tag cannot be empty");
        }
        Ok(Self(trimmed.to_string()))
    }
}

impl Deref for NonEmptyTag {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
