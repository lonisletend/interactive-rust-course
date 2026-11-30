//! 第 05 课练习：枚举建模、模式匹配、Option 组合子与 let...else
//!
//! 请实现以下任务，完成后运行 `verify_exercise.sh 05` 验证。

/// 任务 1：四则运算表达式求值（ADT + 模式匹配）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

impl Expr {
    /// 递归求值：
    /// - 除以 0 时返回 `None`（不要 panic）
    /// - 加减乘除溢出时也返回 `None`（使用 `checked_add`/`checked_sub`/`checked_mul`/`checked_div`）
    pub fn eval(&self) -> Option<i64> {
        let _ = self;
        todo!("使用 match 与 checked_* 算术实现安全表达式求值")
    }
}

/// 任务 2：用 Enum 建模 HTTP 状态码分类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusClass {
    Informational, // 100..=199
    Success,       // 200..=299
    Redirection,   // 300..=399
    ClientError,   // 400..=499
    ServerError,   // 500..=599
    Unknown,
}

pub fn classify_status(code: u16) -> StatusClass {
    let _ = code;
    todo!("使用 match 区间模式分类 HTTP 状态码")
}

/// 任务 3：使用 `let ... else` 解析简单命令字符串：
/// - `"PING"` -> `Some(CliCmd::Ping)`
/// - `"GET <key>"` -> 若 key 非空，返回 `Some(CliCmd::Get(key.to_string()))`
/// - `"SET <key> <value>"` -> 若 key 和 value 均非空，返回 `Some(CliCmd::Set { key, value })`
///   （注意：value 允许包含空格，如 `"SET msg hello world"` 中 key=`"msg"`, value=`"hello world"`）
/// - 其他无效输入返回 `None`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCmd {
    Ping,
    Get(String),
    Set { key: String, value: String },
}

pub fn parse_cli_cmd(input: &str) -> Option<CliCmd> {
    let _ = input;
    todo!("解析 PING / GET / SET 命令")
}

/// 任务 4：从可能为空的配置项列表中，返回第一个非空（trim 后不为空）的字符串切片。
/// 请尽量借用返回 `&str`，不要产生 `String` 分配。
pub fn first_non_empty(candidates: &[Option<String>]) -> Option<&str> {
    let _ = candidates;
    todo!("找出第一个非空的 Option<String> 并返回其 trim 后的 &str")
}
