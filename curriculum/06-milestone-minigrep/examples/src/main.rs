use std::process::ExitCode;

#[derive(Debug)]
struct LineHit<'a> {
    line_no: usize,
    text: &'a str,
}

fn find_lines<'a>(needle: &str, haystack: &'a str) -> Vec<LineHit<'a>> {
    let mut hits = Vec::new();
    for (idx, line) in haystack.lines().enumerate() {
        if line.contains(needle) {
            hits.push(LineHit {
                line_no: idx + 1,
                text: line,
            });
        }
    }
    hits
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let sample = "\
Rust 2024 Edition
Ownership prevents data races
Zero-cost abstractions in rust
";

    println!("收到参数个数: {}", args.len());
    let hits = find_lines("Rust", sample);
    if hits.is_empty() {
        eprintln!("未找到匹配行");
        return ExitCode::FAILURE;
    }

    for hit in hits {
        println!("{}: {}", hit.line_no, hit.text);
    }
    ExitCode::SUCCESS
}
