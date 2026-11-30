use std::mem::size_of;

#[derive(Debug)]
enum Command {
    Quit,
    Echo(String),
    Move { x: i32, y: i32 },
    SleepMs(u64),
}

impl Command {
    fn describe(&self) -> String {
        match self {
            Command::Quit => String::from("退出程序"),
            Command::Echo(msg) => format!("回显: {msg}"),
            Command::Move { x, y } if *x == 0 && *y == 0 => String::from("原地不动"),
            Command::Move { x, y } => format!("移动到 ({x}, {y})"),
            Command::SleepMs(ms @ 1..=1000) => format!("短休眠 {ms}ms"),
            Command::SleepMs(ms) => format!("长休眠 {ms}ms"),
        }
    }
}

fn describe_addr(addr: &str) -> String {
    let Some((host, port_str)) = addr.split_once(':') else {
        return String::from("无效地址（缺少冒号）");
    };
    if host.is_empty() {
        return String::from("无效地址（host 为空）");
    }
    port_str
        .parse::<u16>()
        .ok()
        .map(|p| format!("host={host}, port={p}"))
        .unwrap_or_else(|| String::from("无效端口"))
}

fn main() {
    println!("--- 1. Niche Optimization（Option<&str> 零额外开销）---");
    println!(
        "size_of::<&str>() = {}, size_of::<Option<&str>>() = {}",
        size_of::<&str>(),
        size_of::<Option<&str>>()
    );

    println!("\n--- 2. 带载荷 Enum + 模式匹配 ---");
    let cmds = [
        Command::Move { x: 0, y: 0 },
        Command::Move { x: 3, y: -4 },
        Command::Echo(String::from("hello enum")),
        Command::SleepMs(250),
        Command::SleepMs(5_000),
        Command::Quit,
    ];
    for cmd in &cmds {
        println!("  {} (is_quit={})", cmd.describe(), matches!(cmd, Command::Quit));
    }

    println!("\n--- 3. let ... else 与 Option 组合子 ---");
    for addr in ["127.0.0.1:8080", "invalid", ":9000", "host:notnum"] {
        println!("  {addr} -> {}", describe_addr(addr));
    }

    // 4. 借用匹配 Option<String> 而不移走所有权
    let maybe_token = Some(String::from("abc-123"));
    if let Some(tok) = maybe_token.as_deref() {
        println!("\n借用查看 token: {tok}");
    }
    println!("maybe_token 仍保有所有权: {maybe_token:?}");
}
