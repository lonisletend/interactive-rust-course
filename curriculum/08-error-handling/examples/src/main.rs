use std::error::Error;
use std::num::ParseIntError;

use anyhow::Context;
use thiserror::Error;

/// 库层错误：结构化、可精确 match、自动实现 Display / Error / From
#[derive(Debug, Error)]
enum StorageError {
    #[error("读取文件失败")]
    Io(#[from] std::io::Error),

    #[error("解析整数字段 '{field}' 失败")]
    InvalidNumber {
        field: String,
        #[source]
        source: ParseIntError,
    },

    #[error("缺少必填字段: {0}")]
    MissingField(&'static str),
}

fn parse_timeout_ms(raw: &str) -> Result<u64, StorageError> {
    let (key, val) = raw
        .split_once('=')
        .ok_or(StorageError::MissingField("timeout_ms"))?;
    if key.trim() != "timeout_ms" {
        return Err(StorageError::MissingField("timeout_ms"));
    }
    val.trim()
        .parse::<u64>()
        .map_err(|source| StorageError::InvalidNumber {
            field: key.trim().to_string(),
            source,
        })
}

fn load_timeout_from_file(path: &str) -> Result<u64, StorageError> {
    // 这里的 `?` 借助 #[from] 自动将 io::Error 转换为 StorageError::Io
    let content = std::fs::read_to_string(path)?;
    parse_timeout_ms(&content)
}

/// 应用层入口：使用 anyhow::Result 汇聚错误并附带高层业务上下文
fn run_app(config_path: &str) -> anyhow::Result<u64> {
    let timeout = load_timeout_from_file(config_path)
        .with_context(|| format!("应用初始化失败：无法从 '{config_path}' 加载超时配置"))?;
    Ok(timeout)
}

// [反例 1] 取消注释观察 E0277（未实现 From<ParseIntError> for String 时不能直接用 ?）:
// fn bad_question_mark(s: &str) -> Result<u32, String> {
//     let n: u32 = s.parse()?;
//     Ok(n)
// }

// [反例 2] 取消注释观察 E0277（返回 Result 的函数中不能直接对 Option 使用 ?）:
// fn bad_option_in_result(nums: &[i32]) -> Result<i32, StorageError> {
//     let first = nums.first()?;
//     Ok(*first)
// }

fn main() {
    println!("--- 1. 库层结构化错误与 source() 错误链 ---");
    match parse_timeout_ms("timeout_ms=abc") {
        Ok(ms) => println!("解析成功: {ms}ms"),
        Err(err) => {
            println!("Display 输出: {err}");
            if let Some(src) = err.source() {
                println!("底层根因 source(): {src}");
            }
        }
    }

    println!("\n--- 2. 应用层 anyhow 错误上下文（单行 # 与多行 Debug）---");
    if let Err(err) = run_app("/nonexistent/demo-config.ini") {
        println!("单行串联 ({{err:#}}): {err:#}");
        println!("\n完整错误链 ({{err:?}}):\n{err:?}");

        // 必要时应用层仍然可以向下转型（downcast_ref）检查具体库错误
        if let Some(storage_err) = err.downcast_ref::<StorageError>() {
            println!("\n成功 downcast 到 StorageError: {storage_err:?}");
        }
    }
}
