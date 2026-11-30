use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

fn demo_vec_capacity() {
    println!("--- 1. Vec 容量增长与安全访问 ---");
    let mut nums = Vec::with_capacity(4);
    println!("初始: len={}, cap={}", nums.len(), nums.capacity());

    for i in 1..=5 {
        nums.push(i * 10);
        println!("push({}): len={}, cap={}", i * 10, nums.len(), nums.capacity());
    }

    println!("安全索引 get(2) = {:?}, get(99) = {:?}", nums.get(2), nums.get(99));

    // [反例 1] 取消注释观察 E0502（持有元素不可变引用时触发可能扩容的 push）:
    // let first = &nums[0];
    // nums.push(60);
    // println!("first = {first}");
}

fn demo_hashmap_entry() {
    println!("\n--- 2. HashMap 与 Entry API ---");
    let words = ["rust", "cargo", "rust", "clippy", "rust", "cargo"];
    let mut freq: HashMap<String, usize> = HashMap::new();

    for w in words {
        *freq.entry(w.to_string()).or_insert(0) += 1;
    }

    // 注意：HashMap<String, usize> 可以直接用 &str 查询，无需构造 String
    println!("'rust' 出现次数 = {:?}", freq.get("rust"));
    println!("完整词频 = {freq:?}");

    let mut scores: HashMap<&str, i32> = HashMap::from([("Alice", 80)]);
    scores
        .entry("Alice")
        .and_modify(|s| *s += 15)
        .or_insert(60);
    scores
        .entry("Bob")
        .and_modify(|s| *s += 15)
        .or_insert(60);
    println!("更新后分数 = {scores:?}");
}

fn demo_utf8_strings() {
    println!("\n--- 3. UTF-8 字节 vs Unicode 字符 ---");
    let text = "Hi,Rust🦀中文";
    println!("原文: {text}");
    println!(
        "字节长度 len() = {}, 字符数 chars().count() = {}",
        text.len(),
        text.chars().count()
    );

    print!("char_indices: ");
    for (byte_idx, ch) in text.char_indices() {
        print!("({byte_idx}: '{ch}') ");
    }
    println!();

    // 按前 8 个字符安全截断（不会切在 🦀 或汉字的字节中间）
    let cut_idx = text
        .char_indices()
        .nth(8)
        .map_or(text.len(), |(idx, _)| idx);
    println!("安全截取前 8 个字符: {:?}", &text[..cut_idx]);

    // [反例 2] 取消注释观察 E0277（Rust 禁止用整数直接索引 String / &str）:
    // let owned = String::from("你好");
    // let _ch = owned[0];
}

fn demo_paths_and_os_string() {
    println!("\n--- 4. PathBuf / &Path 与 OsString ---");
    let mut path = PathBuf::from("/var/log");
    path.push("app");
    path.push("server.log");
    println!("拼接路径: {}", path.display());
    println!(
        "file_name = {:?}, extension = {:?}",
        path.file_name(),
        path.extension()
    );

    let backup = path.with_extension("log.bak");
    println!("替换扩展名: {}", backup.display());

    let raw_env = OsString::from("RUST_LOG=info");
    let as_path = Path::new(&raw_env);
    println!("OsString -> Path 展示: {}", as_path.display());
}

fn main() {
    demo_vec_capacity();
    demo_hashmap_entry();
    demo_utf8_strings();
    demo_paths_and_os_string();
}
