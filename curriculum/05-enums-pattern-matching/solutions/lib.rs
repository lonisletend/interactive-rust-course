#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub fn eval(&self) -> Option<i64> {
        match self {
            Expr::Num(n) => Some(*n),
            Expr::Add(l, r) => l.eval()?.checked_add(r.eval()?),
            Expr::Sub(l, r) => l.eval()?.checked_sub(r.eval()?),
            Expr::Mul(l, r) => l.eval()?.checked_mul(r.eval()?),
            Expr::Div(l, r) => l.eval()?.checked_div(r.eval()?),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusClass {
    Informational,
    Success,
    Redirection,
    ClientError,
    ServerError,
    Unknown,
}

pub fn classify_status(code: u16) -> StatusClass {
    match code {
        100..=199 => StatusClass::Informational,
        200..=299 => StatusClass::Success,
        300..=399 => StatusClass::Redirection,
        400..=499 => StatusClass::ClientError,
        500..=599 => StatusClass::ServerError,
        _ => StatusClass::Unknown,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliCmd {
    Ping,
    Get(String),
    Set { key: String, value: String },
}

pub fn parse_cli_cmd(input: &str) -> Option<CliCmd> {
    let trimmed = input.trim();
    if trimmed == "PING" {
        return Some(CliCmd::Ping);
    }

    let (verb, rest) = trimmed.split_once(' ')?;
    let rest = rest.trim();

    match verb {
        "GET" => {
            if rest.is_empty() || rest.contains(char::is_whitespace) {
                return None;
            }
            Some(CliCmd::Get(rest.to_string()))
        }
        "SET" => {
            let (key, val) = rest.split_once(' ')?;
            let val = val.trim();
            if key.is_empty() || val.is_empty() {
                return None;
            }
            Some(CliCmd::Set {
                key: key.to_string(),
                value: val.to_string(),
            })
        }
        _ => None,
    }
}

pub fn first_non_empty(candidates: &[Option<String>]) -> Option<&str> {
    for item in candidates {
        if let Some(s) = item.as_deref() {
            let trimmed = s.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}
