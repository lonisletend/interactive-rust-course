use std::error::Error;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use lesson08_exercises::{
    ConfigError, ServerConfig, load_and_format_endpoint, load_server_config, parse_kv_pairs,
    parse_server_config,
};

fn unique_temp_path(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("lesson08_{tag}_{}_{nanos}.conf", std::process::id()))
}

#[test]
fn test_parse_kv_pairs() {
    let raw = "\n# 服务配置\n  host = 127.0.0.1 \n\nport=8080\ntoken=abc=def\n";
    let map = parse_kv_pairs(raw).expect("valid config");
    assert_eq!(map.get("host").map(String::as_str), Some("127.0.0.1"));
    assert_eq!(map.get("port").map(String::as_str), Some("8080"));
    assert_eq!(map.get("token").map(String::as_str), Some("abc=def"));

    let err = parse_kv_pairs("host=localhost\nbad_line_without_eq\n").unwrap_err();
    match err {
        ConfigError::InvalidFormat { line, content } => {
            assert_eq!(line, 2);
            assert_eq!(content, "bad_line_without_eq");
        }
        other => panic!("expected InvalidFormat, got {other:?}"),
    }

    let empty_key = parse_kv_pairs("  =value").unwrap_err();
    assert!(matches!(
        empty_key,
        ConfigError::InvalidFormat { line: 1, .. }
    ));
}

#[test]
fn test_parse_server_config_success_and_errors() {
    let cfg = parse_server_config("host=0.0.0.0\nport=8080").expect("valid server config");
    assert_eq!(
        cfg,
        ServerConfig {
            host: String::from("0.0.0.0"),
            port: 8080,
        }
    );

    let missing_host = parse_server_config("port=8080").unwrap_err();
    assert!(matches!(missing_host, ConfigError::MissingKey(ref k) if k == "host"));

    let missing_port = parse_server_config("host=localhost").unwrap_err();
    assert!(matches!(missing_port, ConfigError::MissingKey(ref k) if k == "port"));

    let bad_port = parse_server_config("host=localhost\nport=not_a_num").unwrap_err();
    assert!(bad_port.source().is_some(), "InvalidPort 应保留底层 ParseIntError source");
    assert!(matches!(bad_port, ConfigError::InvalidPort { ref raw, .. } if raw == "not_a_num"));

    let low_port = parse_server_config("host=localhost\nport=80").unwrap_err();
    assert!(matches!(low_port, ConfigError::PortOutOfRange(80)));
}

#[test]
fn test_load_server_config_from_file() {
    let path = unique_temp_path("valid");
    std::fs::write(&path, "# demo\nhost = 127.0.0.1\nport = 3000\n").expect("write temp file");

    let cfg = load_server_config(&path).expect("load temp config");
    let _ = std::fs::remove_file(&path);

    assert_eq!(cfg.host, "127.0.0.1");
    assert_eq!(cfg.port, 3000);

    let missing = unique_temp_path("does_not_exist");
    let err = load_server_config(&missing).unwrap_err();
    assert!(matches!(err, ConfigError::Io(_)));
}

#[test]
fn test_load_and_format_endpoint_with_anyhow_context() {
    let path = unique_temp_path("endpoint");
    std::fs::write(&path, "host=api.local\nport=9000\n").expect("write temp file");

    let endpoint = load_and_format_endpoint(&path).expect("format endpoint");
    let _ = std::fs::remove_file(&path);
    assert_eq!(endpoint, "http://api.local:9000");

    let missing = unique_temp_path("missing_endpoint");
    let err = load_and_format_endpoint(&missing).unwrap_err();
    let msg = format!("{err:#}");
    assert!(
        msg.contains(&missing.display().to_string()),
        "anyhow 错误上下文应包含文件路径，实际: {msg}"
    );
    assert!(
        err.downcast_ref::<ConfigError>().is_some(),
        "应保留底层 ConfigError 以支持 downcast_ref"
    );
}
