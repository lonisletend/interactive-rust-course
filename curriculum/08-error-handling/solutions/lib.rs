use std::collections::HashMap;
use std::num::ParseIntError;
use std::path::Path;

use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("读取配置文件失败")]
    Io(#[from] std::io::Error),

    #[error("第 {line} 行格式错误: {content}")]
    InvalidFormat { line: usize, content: String },

    #[error("缺少必填配置项: {0}")]
    MissingKey(String),

    #[error("无效端口号 '{raw}'")]
    InvalidPort {
        raw: String,
        #[source]
        source: ParseIntError,
    },

    #[error("端口号 {0} 超出非特权端口范围（要求 >= 1024）")]
    PortOutOfRange(u16),
}

pub fn parse_kv_pairs(input: &str) -> Result<HashMap<String, String>, ConfigError> {
    let mut pairs = HashMap::new();

    for (idx, raw_line) in input.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let Some((key, value)) = trimmed.split_once('=') else {
            return Err(ConfigError::InvalidFormat {
                line: line_no,
                content: trimmed.to_string(),
            });
        };

        let key = key.trim();
        let value = value.trim();
        if key.is_empty() {
            return Err(ConfigError::InvalidFormat {
                line: line_no,
                content: trimmed.to_string(),
            });
        }

        pairs.insert(key.to_string(), value.to_string());
    }

    Ok(pairs)
}

pub fn parse_server_config(input: &str) -> Result<ServerConfig, ConfigError> {
    let mut pairs = parse_kv_pairs(input)?;

    let host = pairs
        .remove("host")
        .filter(|h| !h.is_empty())
        .ok_or_else(|| ConfigError::MissingKey(String::from("host")))?;

    let raw_port = pairs
        .remove("port")
        .ok_or_else(|| ConfigError::MissingKey(String::from("port")))?;

    let port = raw_port
        .parse::<u16>()
        .map_err(|source| ConfigError::InvalidPort {
            raw: raw_port,
            source,
        })?;

    if port < 1024 {
        return Err(ConfigError::PortOutOfRange(port));
    }

    Ok(ServerConfig { host, port })
}

pub fn load_server_config(path: &Path) -> Result<ServerConfig, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    parse_server_config(&content)
}

pub fn load_and_format_endpoint(path: &Path) -> anyhow::Result<String> {
    let cfg = load_server_config(path)
        .with_context(|| format!("加载服务配置文件失败: {}", path.display()))?;
    Ok(format!("http://{}:{}", cfg.host, cfg.port))
}
