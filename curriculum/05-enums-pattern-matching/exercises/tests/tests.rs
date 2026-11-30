use lesson05_exercises::{
    CliCmd, Expr, StatusClass, classify_status, first_non_empty, parse_cli_cmd,
};

#[test]
fn test_expr_eval() {
    // (10 + 5) * 2 / 3 == 10
    let e = Expr::Div(
        Box::new(Expr::Mul(
            Box::new(Expr::Add(Box::new(Expr::Num(10)), Box::new(Expr::Num(5)))),
            Box::new(Expr::Num(2)),
        )),
        Box::new(Expr::Num(3)),
    );
    assert_eq!(e.eval(), Some(10));

    let div_zero = Expr::Div(Box::new(Expr::Num(10)), Box::new(Expr::Num(0)));
    assert_eq!(div_zero.eval(), None);

    let overflow = Expr::Add(Box::new(Expr::Num(i64::MAX)), Box::new(Expr::Num(1)));
    assert_eq!(overflow.eval(), None);
}

#[test]
fn test_classify_status() {
    assert_eq!(classify_status(101), StatusClass::Informational);
    assert_eq!(classify_status(200), StatusClass::Success);
    assert_eq!(classify_status(302), StatusClass::Redirection);
    assert_eq!(classify_status(404), StatusClass::ClientError);
    assert_eq!(classify_status(503), StatusClass::ServerError);
    assert_eq!(classify_status(99), StatusClass::Unknown);
    assert_eq!(classify_status(600), StatusClass::Unknown);
}

#[test]
fn test_parse_cli_cmd() {
    assert_eq!(parse_cli_cmd("PING"), Some(CliCmd::Ping));
    assert_eq!(parse_cli_cmd("  PING  "), Some(CliCmd::Ping));
    assert_eq!(
        parse_cli_cmd("GET user:1"),
        Some(CliCmd::Get(String::from("user:1")))
    );
    assert_eq!(parse_cli_cmd("GET   "), None);
    assert_eq!(
        parse_cli_cmd("SET greeting hello rust world"),
        Some(CliCmd::Set {
            key: String::from("greeting"),
            value: String::from("hello rust world"),
        })
    );
    assert_eq!(parse_cli_cmd("SET onlykey"), None);
    assert_eq!(parse_cli_cmd("SET key   "), None);
    assert_eq!(parse_cli_cmd("DEL x"), None);
}

#[test]
fn test_first_non_empty() {
    let items = vec![
        None,
        Some(String::from("   ")),
        Some(String::from("  rust  ")),
        Some(String::from("later")),
    ];
    assert_eq!(first_non_empty(&items), Some("rust"));
    assert_eq!(first_non_empty(&[None, Some(String::new())]), None);
}
