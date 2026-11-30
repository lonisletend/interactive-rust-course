//! 第 22 课参考实现：过程宏与 Serde 工程实战

use std::collections::HashSet;

use serde::{Deserialize, Deserializer, Serialize};

fn default_port() -> u16 {
    8080
}

fn default_max_retries() -> u32 {
    3
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ServiceConfig {
    #[serde(alias = "name")]
    pub service_name: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    #[serde(default)]
    pub debug_mode: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_token: Option<String>,
}

pub fn parse_service_config(json: &str) -> Result<ServiceConfig, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn serialize_service_config(cfg: &ServiceConfig) -> Result<String, serde_json::Error> {
    serde_json::to_string(cfg)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum AuditEvent {
    UserLogin {
        user_id: u64,
        ip: String,
    },
    ConfigUpdated {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        old_value: Option<String>,
        new_value: String,
    },
    SystemShutdown,
}

pub fn parse_audit_event(json: &str) -> Result<AuditEvent, serde_json::Error> {
    serde_json::from_str(json)
}

pub fn serialize_audit_event(event: &AuditEvent) -> Result<String, serde_json::Error> {
    serde_json::to_string(event)
}

fn deserialize_csv_tags<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for part in raw.split(',') {
        let normalized = part.trim().to_ascii_lowercase();
        if !normalized.is_empty() && seen.insert(normalized.clone()) {
            result.push(normalized);
        }
    }
    Ok(result)
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TagRequest {
    pub owner: String,
    #[serde(deserialize_with = "deserialize_csv_tags")]
    pub tags: Vec<String>,
}

pub fn parse_tag_request(json: &str) -> Result<TagRequest, serde_json::Error> {
    serde_json::from_str(json)
}

#[derive(Deserialize)]
struct RawRateLimitRule {
    route: String,
    max_per_sec: u32,
    burst: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "RawRateLimitRule")]
pub struct RateLimitRule {
    pub route: String,
    pub max_per_sec: u32,
    pub burst: u32,
}

impl TryFrom<RawRateLimitRule> for RateLimitRule {
    type Error = &'static str;

    fn try_from(raw: RawRateLimitRule) -> Result<Self, Self::Error> {
        let route = raw.route.trim();
        if !route.starts_with('/') {
            return Err("route must start with '/'");
        }
        if raw.max_per_sec == 0 {
            return Err("max_per_sec must be greater than 0");
        }
        if raw.burst < raw.max_per_sec {
            return Err("burst must be greater than or equal to max_per_sec");
        }
        Ok(Self {
            route: route.to_string(),
            max_per_sec: raw.max_per_sec,
            burst: raw.burst,
        })
    }
}

pub fn parse_rate_limit(json: &str) -> Result<RateLimitRule, serde_json::Error> {
    serde_json::from_str(json)
}
