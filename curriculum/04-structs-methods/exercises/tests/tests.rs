use lesson04_exercises::{BoundedCounter, PoolConfig, Port};

#[test]
fn test_port_newtype() {
    assert_eq!(Port::new(0), None);
    let p = Port::new(8080).expect("8080 should be valid");
    assert_eq!(p.value(), 8080);
    // Port 是 Copy 类型，value(self) 后仍可继续使用
    assert_eq!(p.value(), 8080);
}

#[test]
fn test_bounded_counter() {
    let mut c = BoundedCounter::new(2);
    assert_eq!(c.value(), 0);
    assert!(c.increment());
    assert!(c.increment());
    assert!(!c.increment());
    assert_eq!(c.value(), 2);

    c.reset();
    assert_eq!(c.value(), 0);
    assert!(c.increment());
    assert_eq!(c.into_value(), 1);
}

#[test]
fn test_pool_config_builder_defaults_and_overrides() {
    let default_cfg = PoolConfig::builder("localhost").build().expect("valid");
    assert_eq!(default_cfg.host(), "localhost");
    assert_eq!(default_cfg.port(), 5432);
    assert_eq!(default_cfg.max_size(), 16);
    assert!(!default_cfg.tls());

    let custom = PoolConfig::builder("db.internal")
        .port(6432)
        .max_size(64)
        .tls(true)
        .build()
        .expect("valid");
    assert_eq!(custom.host(), "db.internal");
    assert_eq!(custom.port(), 6432);
    assert_eq!(custom.max_size(), 64);
    assert!(custom.tls());
}

#[test]
fn test_pool_config_builder_validation() {
    assert_eq!(PoolConfig::builder("   ").build(), None);
    assert_eq!(PoolConfig::builder("db").port(0).build(), None);
    assert_eq!(PoolConfig::builder("db").max_size(0).build(), None);
}
