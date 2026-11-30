//! 第 06 课里程碑实战：Mini-Grep 核心库
//!
//! 需求说明：
//! 1. 实现 `SearchConfig::parse(args: &[String]) -> Result<SearchConfig, SearchError>`：
//!    - `args[0]` 是程序名，应跳过（就像 `std::env::args()` 的惯例）。
//!    - 支持可选标志 `-i` 或 `--ignore-case`（可出现在参数任意位置），开启大小写不敏感匹配。
//!    - 去除标志后，必须恰好剩下 2 个位置参数：`<query>` 和 `<file_path>`；
//!      数量不对返回 `Err(SearchError::InvalidArgs(...))`。
//!    - 若 `<query>` 为空字符串，返回 `Err(SearchError::EmptyQuery)`。
//! 2. 实现 `search<'a>(query: &str, contents: &'a str, mode: CaseMode) -> Vec<MatchLine<'a>>`：
//!    - 行号 `line_number` 从 1 开始。
//!    - 返回的 `text` 直接切片借用自 `contents`（大小写不敏感时仅比较副本，返回的 `text` 仍是原行切片！）。
//! 3. 实现 `run_on_file(config: &SearchConfig) -> Result<Vec<String>, SearchError>`：
//!    - 读取 `config.file_path`，若失败返回 `Err(SearchError::Io(err.to_string()))`。
//!    - 调用 `search`，将每条命中格式化为 `"{line_number}: {text}"` 返回。
//! 4. 顺便完善 `src/main.rs`，使其可作为真正的命令行工具运行。

use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseMode {
    Sensitive,
    Insensitive,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchConfig {
    pub query: String,
    pub file_path: String,
    pub case_mode: CaseMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchLine<'a> {
    pub line_number: usize,
    pub text: &'a str,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SearchError {
    InvalidArgs(String),
    EmptyQuery,
    Io(String),
}

impl SearchConfig {
    pub fn parse(args: &[String]) -> Result<Self, SearchError> {
        let _ = args;
        todo!("解析 CLI 参数，支持 -i / --ignore-case 与 <query> <file_path>")
    }
}

pub fn search<'a>(query: &str, contents: &'a str, mode: CaseMode) -> Vec<MatchLine<'a>> {
    let _ = (query, contents, mode);
    todo!("实现区分/不区分大小写的零拷贝行搜索")
}

pub fn run_on_file(config: &SearchConfig) -> Result<Vec<String>, SearchError> {
    let _ = (config, fs::read_to_string as fn(&str) -> _);
    todo!("读取文件并格式化匹配结果")
}
