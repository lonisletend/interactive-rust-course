use lesson22_exercises::{
    AuditEvent, RateLimitRule, ServiceConfig, TagRequest, parse_audit_event, parse_rate_limit,
    parse_service_config, parse_tag_request, serialize_audit_event, serialize_service_config,
};

#[test]
fn test_service_config_serde() {
    // 使用历史别名 "name" + 默认值
    let cfg = parse_service_config(r#"{"name": "gateway"}"#).expect("应成功解析默认值与别名");
    assert_eq!(
        cfg,
        ServiceConfig {
            service_name: String::from("gateway"),
            port: 8080,
            max_retries: 3,
            debug_mode: false,
            api_token: None,
        }
    );

    // 序列化应输出 camelCase 且省略 apiToken
    let json = serialize_service_config(&cfg).expect("序列化成功");
    let val: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(val["serviceName"], "gateway");
    assert_eq!(val["port"], 8080);
    assert_eq!(val["maxRetries"], 3);
    assert_eq!(val["debugMode"], false);
    assert!(val.get("apiToken").is_none());

    // 显式传值与拒绝未知字段
    let full = parse_service_config(
        r#"{"serviceName":"auth","port":9000,"maxRetries":5,"debugMode":true,"apiToken":"sec-1"}"#,
    )
    .expect("完整字段应解析成功");
    assert_eq!(full.port, 9000);
    assert_eq!(full.api_token.as_deref(), Some("sec-1"));

    let unknown = parse_service_config(r#"{"serviceName":"auth","unknownField":123}"#);
    assert!(unknown.is_err(), "未知字段必须被 deny_unknown_fields 拒绝");
}

#[test]
fn test_audit_event_tagged_enum() {
    let login_json = r#"{"event":"user_login","user_id":42,"ip":"127.0.0.1"}"#;
    let login = parse_audit_event(login_json).expect("解析 user_login");
    assert_eq!(
        login,
        AuditEvent::UserLogin {
            user_id: 42,
            ip: String::from("127.0.0.1"),
        }
    );

    let updated = AuditEvent::ConfigUpdated {
        key: String::from("log_level"),
        old_value: None,
        new_value: String::from("debug"),
    };
    let updated_json = serialize_audit_event(&updated).expect("序列化 config_updated");
    let val: serde_json::Value = serde_json::from_str(&updated_json).unwrap();
    assert_eq!(val["event"], "config_updated");
    assert_eq!(val["key"], "log_level");
    assert_eq!(val["new_value"], "debug");
    assert!(val.get("old_value").is_none());
    assert_eq!(parse_audit_event(&updated_json).unwrap(), updated);

    let shutdown = AuditEvent::SystemShutdown;
    let shutdown_json = serialize_audit_event(&shutdown).unwrap();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&shutdown_json).unwrap(),
        serde_json::json!({"event": "system_shutdown"})
    );
    assert_eq!(parse_audit_event(&shutdown_json).unwrap(), shutdown);
}

#[test]
fn test_tag_request_deserialize_with() {
    let req = parse_tag_request(r#"{"owner":"alice","tags":"rust, Serde , macros, rust,  ,ASYNC"}"#)
        .expect("应成功归一化 tags");
    assert_eq!(
        req,
        TagRequest {
            owner: String::from("alice"),
            tags: vec![
                String::from("rust"),
                String::from("serde"),
                String::from("macros"),
                String::from("async"),
            ],
        }
    );

    let empty = parse_tag_request(r#"{"owner":"bob","tags":" , , "}"#).expect("空标签列表合法");
    assert!(empty.tags.is_empty());
}

#[test]
fn test_rate_limit_try_from_validation() {
    let ok = parse_rate_limit(r#"{"route":" /api/v1/orders ","max_per_sec":100,"burst":200}"#)
        .expect("合法限流规则应解析成功");
    assert_eq!(
        ok,
        RateLimitRule {
            route: String::from("/api/v1/orders"),
            max_per_sec: 100,
            burst: 200,
        }
    );

    // route 不以 '/' 开头
    assert!(parse_rate_limit(r#"{"route":"api/orders","max_per_sec":10,"burst":10}"#).is_err());
    // max_per_sec == 0
    assert!(parse_rate_limit(r#"{"route":"/health","max_per_sec":0,"burst":10}"#).is_err());
    // burst < max_per_sec
    assert!(parse_rate_limit(r#"{"route":"/health","max_per_sec":50,"burst":20}"#).is_err());
}
