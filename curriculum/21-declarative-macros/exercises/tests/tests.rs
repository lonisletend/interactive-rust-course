use std::collections::HashSet;

use lesson21_exercises::{count_args, define_id_type, pipe, str_map};

#[test]
fn test_str_map() {
    let empty = str_map! {};
    assert!(empty.is_empty());

    let dynamic_val = String::from("2024");
    let cfg = str_map! {
        "lang" => "rust",
        String::from("edition") => dynamic_val,
        "mode" => "release",
    };
    assert_eq!(cfg.len(), 3);
    assert_eq!(cfg.get("lang").map(String::as_str), Some("rust"));
    assert_eq!(cfg.get("edition").map(String::as_str), Some("2024"));
    assert_eq!(cfg.get("mode").map(String::as_str), Some("release"));
}

#[test]
fn test_count_args() {
    const fn check_const_count() -> usize {
        count_args!(10, 20, 30, 40)
    }

    assert_eq!(count_args!(), 0);
    assert_eq!(count_args!("only-one"), 1);
    assert_eq!(count_args!(1 + 1, "two", true,), 3);
    assert_eq!(check_const_count(), 4);
}

#[test]
fn test_pipe_and_hygiene() {
    let single: i32 = pipe!(42);
    assert_eq!(single, 42);

    // 故意使用常见短变量名 `f` 和 `v`，验证宏卫生性不会发生变量覆盖
    let f = 10_i32;
    let v: i32 = pipe!(f => |x| x + 5 => |x| x * 2);
    assert_eq!(v, 30);
    assert_eq!(f, 10);

    let cleaned: String = pipe!(
        "  hello_macro  "
        => str::trim
        => |s: &str| s.replace('_', "-")
        => |s: String| s.to_uppercase(),
    );
    assert_eq!(cleaned, "HELLO-MACRO");
}

define_id_type!(pub OrderId(u64));
define_id_type!(TenantId(u32));

#[test]
fn test_define_id_type() {
    let order = OrderId::new(1001);
    assert_eq!(order.get(), 1001);
    assert_eq!(order.to_string(), "1001");

    let from_raw: OrderId = 1001_u64.into();
    assert_eq!(order, from_raw);

    let t1 = TenantId::from(7_u32);
    let t2 = TenantId::new(8);
    assert_eq!(format!("tenant={t1}"), "tenant=7");

    let mut set = HashSet::new();
    set.insert(t1);
    set.insert(t2);
    assert_eq!(set.len(), 2);
}
