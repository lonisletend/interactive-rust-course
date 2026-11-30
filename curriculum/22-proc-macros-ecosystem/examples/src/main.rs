use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

fn default_timeout_ms() -> u64 {
    3_000
}

/// 1. 常用容器/字段属性组合：camelCase、别名、默认值、跳过 None、拒绝未知字段
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct HttpClientConfig {
    #[serde(alias = "endpoint")]
    base_url: String,
    #[serde(default = "default_timeout_ms")]
    timeout_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bearer_token: Option<String>,
}

/// 2. 内部标签枚举（最常见于 JSON 事件/Webhook 协议）
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum JobEvent {
    Started { job_id: u64 },
    Completed { job_id: u64, elapsed_ms: u64 },
    Cancelled,
}

/// 3. 相邻标签枚举（适合包含元组变体或原生类型的协议）
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
enum WireValue {
    Text(String),
    Number(i64),
}

// [反例] 内部标签枚举不能包含原生元组变体（编译可通过，但序列化会返回 Err）：
// #[derive(Serialize)]
// #[serde(tag = "type")]
// enum BrokenTagged {
//     Text(String), // serde_json::to_string(&BrokenTagged::Text("hi".into())) -> Err!
// }

/// 4. 自定义字段反序列化转换（deserialize_with）：规范化去空格转小写
fn deserialize_trimmed_lower<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let raw = String::deserialize(deserializer)?;
    Ok(raw.trim().to_ascii_lowercase())
}

/// 5. 使用 try_from 在反序列化阶段守住领域不变量（Port 必须在 1..=65535）
#[derive(Debug, Deserialize)]
struct RawPort(u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawPort")]
struct NonZeroPort(u16);

impl TryFrom<RawPort> for NonZeroPort {
    type Error = &'static str;

    fn try_from(raw: RawPort) -> Result<Self, Self::Error> {
        if raw.0 == 0 {
            Err("port must be in 1..=65535")
        } else {
            Ok(Self(raw.0))
        }
    }
}

/// 6. 结合 deserialize_with、try_from 与 flatten 透传扩展字段
#[derive(Debug, Deserialize)]
struct PluginSpec {
    #[serde(deserialize_with = "deserialize_trimmed_lower")]
    name: String,
    port: NonZeroPort,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_json::Value>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("--- 1. 容器与字段宏属性 ---");
    let raw_cfg = r#"{"endpoint": "https://api.example.com"}"#;
    let cfg: HttpClientConfig = serde_json::from_str(raw_cfg)?;
    println!("反序列化: {cfg:?}");
    println!("再序列化(自动跳过 None): {}", serde_json::to_string(&cfg)?);

    // [反例] deny_unknown_fields 会直接拦截拼写错误的字段：
    // let bad_cfg = r#"{"baseUrl": "https://api.example.com", "timeOutMs": 1000}"#;
    // let _: HttpClientConfig = serde_json::from_str(bad_cfg)?; // Err: unknown field `timeOutMs`

    println!("\n--- 2. 内部标签 vs 相邻标签枚举 ---");
    let events = [
        JobEvent::Started { job_id: 7 },
        JobEvent::Completed {
            job_id: 7,
            elapsed_ms: 42,
        },
        JobEvent::Cancelled,
    ];
    for ev in &events {
        println!("  内部标签: {}", serde_json::to_string(ev)?);
    }
    let wire = WireValue::Text(String::from("hello serde"));
    println!("  相邻标签: {}", serde_json::to_string(&wire)?);

    println!("\n--- 3. deserialize_with + try_from + flatten ---");
    let plugin_json = r#"{"name": "  Metrics-Exporter  ", "port": 9090, "region": "ap-east", "retries": 2}"#;
    let spec: PluginSpec = serde_json::from_str(plugin_json)?;
    println!(
        "合法插件配置: name={}, port={}, extra={:?}",
        spec.name, spec.port.0, spec.extra
    );

    let invalid_port = r#"{"name": "broken", "port": 0}"#;
    let err = serde_json::from_str::<PluginSpec>(invalid_port).unwrap_err();
    println!("非法端口在反序列化阶段被拦截: {err}");

    Ok(())
}
