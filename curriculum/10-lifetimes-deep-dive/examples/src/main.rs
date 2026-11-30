/// 1. 单一生命周期：返回值可能来自 x 或 y，取两者较短的生命周期
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.chars().count() >= y.chars().count() {
        x
    } else {
        y
    }
}

/// 2. 独立生命周期：返回值只借用 haystack，与 needle 的匿名生命周期独立
fn find_prefix<'a>(haystack: &'a str, needle: &str) -> Option<&'a str> {
    let idx = haystack.find(needle)?;
    Some(&haystack[..idx])
}

/// 3. 结构体持有引用：零拷贝日志视图
#[derive(Debug)]
struct LogEntry<'a> {
    level: &'a str,
    message: &'a str,
}

impl<'a> LogEntry<'a> {
    fn parse(line: &'a str) -> Option<Self> {
        let (level, message) = line.split_once(':')?;
        Some(Self {
            level: level.trim(),
            message: message.trim(),
        })
    }

    // 省略规则 3：返回值自动借用自 &self（也可显式返回 &'a str 以脱钩 &self 借用）
    fn level(&self) -> &'a str {
        self.level
    }
}

/// 4. T: 'static 表示类型不含非 'static 引用，拥有所有权的 String 完全满足！
fn store_owned<T: std::fmt::Debug + 'static>(val: T) {
    println!("满足 T: 'static 的值: {val:?}");
}

/// 5. HRTB (for<'a>): 闭包必须能接收函数内部创建的局部短命切片
fn transform_local<F>(raw: &str, f: F) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    let local_upper = raw.trim().to_ascii_uppercase();
    f(&local_upper).to_string()
}

// 6. Rust 2024 精确捕获 `+ use<'a>`：
// 返回的迭代器只捕获 `'a`（text），不捕获 `tag` 的借用！
fn filter_with_tag<'a>(text: &'a str, tag: &str) -> impl Iterator<Item = &'a str> + use<'a> {
    let owned_tag = tag.to_owned();
    text.lines().filter(move |line| line.contains(&owned_tag))
}

fn main() {
    println!("--- 1. 显式生命周期与独立生命周期 ---");
    let long_lived = String::from("rust-2024-edition");
    let before_dash = {
        let short_needle = String::from("-2024");
        // short_needle 在块结束就被释放，但 before_dash 依然有效，因为只绑定了 long_lived 的生命周期！
        find_prefix(&long_lived, &short_needle)
    };
    println!("longest = {}, before_dash = {before_dash:?}", longest("abc", "rust"));

    // [反例 1] 取消注释观察 E0597（引用活得比源数据更久）:
    // let result;
    // {
    //     let temp = String::from("temporary");
    //     result = longest(&long_lived, &temp);
    // }
    // println!("{result}");

    println!("\n--- 2. 结构体持有引用 ---");
    let raw_line = String::from("INFO: server ready");
    if let Some(entry) = LogEntry::parse(&raw_line) {
        println!(
            "解析结果: {entry:?}, level = {}, message = {}",
            entry.level(),
            entry.message
        );
    }

    println!("\n--- 3. T: 'static 接受拥有所有权的 String ---");
    let owned_msg = String::from("我是堆上分配的局部 String，但我也满足 T: 'static!");
    store_owned(owned_msg);

    println!("\n--- 4. 高阶 Trait Bound (for<'a>) ---");
    let first_token = transform_local("  hello rust lifetimes  ", |s| {
        s.split_whitespace().next().unwrap_or("")
    });
    println!("HRTB 提取首词: {first_token}");

    println!("\n--- 5. Rust 2024 `+ use<'a>` 精确捕获 ---");
    let logs = "INFO: boot\nWARN: slow disk\nINFO: ready";
    let matched_iter = {
        let ephemeral_tag = String::from("INFO");
        // 若没有 `+ use<'a>`，此处会报 E0597：ephemeral_tag does not live long enough
        filter_with_tag(logs, &ephemeral_tag)
    };
    let lines: Vec<&str> = matched_iter.collect();
    println!("tag 已销毁后仍可安全迭代: {lines:?}");

    // [反例 2] 若把 filter_with_tag 的 `+ use<'a>` 删掉，在 Rust 2024 中上面代码块会报 E0597！
}
