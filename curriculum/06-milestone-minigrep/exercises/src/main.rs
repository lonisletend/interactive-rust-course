use std::process::ExitCode;

use lesson06_exercises::{SearchConfig, run_on_file};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let config = match SearchConfig::parse(&args) {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("参数错误: {err:?}");
            eprintln!("用法: minigrep [-i|--ignore-case] <query> <file_path>");
            return ExitCode::FAILURE;
        }
    };

    match run_on_file(&config) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("执行失败: {err:?}");
            ExitCode::FAILURE
        }
    }
}
