//! 第 08 课练习：工业级错误处理（thiserror + ? + anyhow Context）
//!
//! 请实现以下 4 个函数，完成后运行 `verify_exercise.sh 08` 验证。

use std::collections::HashMap;
use std::num::ParseIntError;
use std::path::Path;

use thiserror::Error;

/// 服务配置结构
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

/// 库层结构化错误定义（使用 thiserror）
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

/// 任务 1：逐行解析 `KEY=VALUE` 配置文本
///
/// 规则：
/// - 行号从 1 开始计数（用于报错）；
/// - 对每行先做 `trim()`：若为空行或以 `#` 开头，跳过；
/// - 使用 `split_once('=')` 切分键值并对 key 和 value 分别 `trim()`；
/// - 若不包含 `=` 或 key 为空，返回 `Err(ConfigError::InvalidFormat { line, content })`
///   （其中 `content` 为该行 trim 后的内容）；
/// - 重复的 key 后者覆盖前者。
pub fn parse_kv_pairs(input: &str) -> Result<HashMap<String, String>, ConfigError> {
    let _ = input;
    todo!("逐行解析 KEY=VALUE，跳过空行与注释行，格式非法时返回 ConfigError::InvalidFormat")
}

/// 任务 2：解析并校验 `ServerConfig`
///
/// 规则：
/// - 调用 `parse_kv_pairs(input)?` 获取键值对；
/// - 提取 `host`（若缺失或为空字符串，返回 `ConfigError::MissingKey("host".into())`）；
/// - 提取 `port`（若缺失，返回 `ConfigError::MissingKey("port".into())`）；
/// - 将 `port` 解析为 `u16`，失败时转为 `ConfigError::InvalidPort { raw, source }`；
/// - 校验 `port >= 1024`，否则返回 `ConfigError::PortOutOfRange(port)`。
pub fn parse_server_config(input: &str) -> Result<ServerConfig, ConfigError> {
    let _ = input;
    todo!("提取并校验 host 与 port，返回 ServerConfig 或对应 ConfigError")
}

/// 任务 3：从文件加载 `ServerConfig`
///
/// 规则：
/// - 使用 `std::fs::read_to_string(path)?`（利用 `#[from]` 自动转换为 `ConfigError::Io`）；
/// - 调用 `parse_server_config(&content)` 并返回结果。
pub fn load_server_config(path: &Path) -> Result<ServerConfig, ConfigError> {
    let _ = path;
    todo!("读取文件并解析为 ServerConfig")
}

/// 任务 4：应用层入口——加载配置并格式化访问地址
///
/// 规则：
/// - 调用 `load_server_config(path)`；
/// - 使用 `anyhow::Context::with_context` 附加包含文件路径（`path.display()`）的错误上下文；
/// - 成功时返回 `"http://{host}:{port}"`。
pub fn load_and_format_endpoint(path: &Path) -> anyhow::Result<String> {
    let _ = path;
    todo!("使用 anyhow::Context::with_context 包装错误并返回 http://host:port")
}
