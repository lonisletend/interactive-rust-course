//! 第 22 课练习：过程宏与 Serde 工程实战
//!
//! 请为以下类型补充合适的 `#[derive(Serialize, Deserialize)]` 与 `#[serde(...)]` 属性，
//! 并实现对应的解析/序列化函数。完成后运行 `verify_exercise.sh 22` 验证。

/// 任务 1：服务配置结构体
///
/// JSON 协议约定：
/// - 所有字段采用 `camelCase`（`serviceName`、`port`、`maxRetries`、`debugMode`、`apiToken`）
/// - `service_name` 同时兼容历史别名 `"name"`
/// - `port` 缺省值为 `8080`
/// - `max_retries` 缺省值为 `3`
/// - `debug_mode` 缺省值为 `false`
/// - `api_token` 为 `None` 时，序列化输出必须省略该字段
/// - 必须拒绝任何未知字段（`deny_unknown_fields`）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceConfig {
    pub service_name: String,
    pub port: u16,
    pub max_retries: u32,
    pub debug_mode: bool,
    pub api_token: Option<String>,
}

pub fn parse_service_config(json: &str) -> Result<ServiceConfig, serde_json::Error> {
    let _ = json;
    todo!("为 ServiceConfig 标注 serde 属性并实现 JSON 反序列化")
}

pub fn serialize_service_config(cfg: &ServiceConfig) -> Result<String, serde_json::Error> {
    let _ = cfg;
    todo!("将 ServiceConfig 序列化为 JSON 字符串")
}

/// 任务 2：内部标签事件协议枚举
///
/// JSON 协议约定：
/// - 使用内部标签 `event`，变体名转为 `snake_case`：
///   - `UserLogin` -> `{"event":"user_login","user_id":42,"ip":"127.0.0.1"}`
///   - `ConfigUpdated` -> `{"event":"config_updated","key":"log_level","new_value":"debug"}`
///     （注意：`old_value` 为 `None` 时序列化省略该字段，存在时才输出）
///   - `SystemShutdown` -> `{"event":"system_shutdown"}`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditEvent {
    UserLogin {
        user_id: u64,
        ip: String,
    },
    ConfigUpdated {
        key: String,
        old_value: Option<String>,
        new_value: String,
    },
    SystemShutdown,
}

pub fn parse_audit_event(json: &str) -> Result<AuditEvent, serde_json::Error> {
    let _ = json;
    todo!("为 AuditEvent 标注内部标签 serde 属性并实现 JSON 反序列化")
}

pub fn serialize_audit_event(event: &AuditEvent) -> Result<String, serde_json::Error> {
    let _ = event;
    todo!("将 AuditEvent 序列化为 JSON 字符串")
}

/// 任务 3：使用 `#[serde(deserialize_with = "...")]` 反序列化逗号分隔标签
///
/// JSON 示例：`{"owner": "alice", "tags": "rust, Serde , macros, rust,  "}`
/// 要求：
/// - `tags` 在 JSON 中是单个字符串，按 `,` 拆分
/// - 每个标签去首尾空白、转 ASCII 小写、忽略空串、按首次出现顺序去重
/// - 例如上例解析后 `tags == vec!["rust", "serde", "macros"]`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagRequest {
    pub owner: String,
    pub tags: Vec<String>,
}

pub fn parse_tag_request(json: &str) -> Result<TagRequest, serde_json::Error> {
    let _ = json;
    todo!("使用 deserialize_with 解析并归一化逗号分隔的 tags")
}

/// 任务 4：使用 `#[serde(try_from = "...")]` 在反序列化阶段校验领域不变量
///
/// JSON 示例：`{"route": " /api/v1/orders ", "max_per_sec": 100, "burst": 200}`
/// 不变量要求（任一不满足时反序列化直接返回 `Err`）：
/// 1. `route` 去除首尾空白后必须以 `'/'` 开头（并保存 trim 后的结果）
/// 2. `max_per_sec` 必须大于 0
/// 3. `burst` 必须大于等于 `max_per_sec`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RateLimitRule {
    pub route: String,
    pub max_per_sec: u32,
    pub burst: u32,
}

pub fn parse_rate_limit(json: &str) -> Result<RateLimitRule, serde_json::Error> {
    let _ = json;
    todo!("使用 try_from 在反序列化阶段校验 RateLimitRule 不变量")
}
