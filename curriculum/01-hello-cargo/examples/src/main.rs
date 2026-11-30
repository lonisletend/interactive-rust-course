const MAX_ATTEMPTS: u32 = 5;

fn main() {
    // 1. 默认不可变与变量遮蔽（Shadowing）
    let input = "  42  ";
    let input = input.trim();
    let input: u32 = input.parse().expect("有效数字");
    println!("解析结果: {input} (MAX_ATTEMPTS = {MAX_ATTEMPTS})");

    // 2. 块表达式与 if 表达式
    let label = if input >= 40 { "high" } else { "low" };
    let scaled = {
        let base = input * 2;
        base + 1 // 注意：无分号，作为块表达式返回值
    };
    println!("奇偶性: {label}, scaled = {scaled}");

    // 3. loop 作为表达式返回值 + 外层标签跳出
    let mut attempt = 0;
    let first_hit = 'search: loop {
        attempt += 1;
        for step in 1..=3 {
            if attempt * step >= 6 {
                break 'search (attempt, step);
            }
        }
        if attempt >= MAX_ATTEMPTS {
            break (0, 0);
        }
    };
    println!("首次命中 (attempt, step) = {first_hit:?}");

    // 4. 显式溢出语义（比盲目依赖回绕或 panic 更安全）
    let near_max = u8::MAX - 2;
    println!(
        "checked_add(5) = {:?}, saturating_add(5) = {}, wrapping_add(5) = {}",
        near_max.checked_add(5),
        near_max.saturating_add(5),
        near_max.wrapping_add(5)
    );

    // [反例 1] 取消注释观察 E0384（修改不可变变量）:
    // let x = 1;
    // x = 2;

    // [反例 2] 取消注释观察 E0308（if 分支类型不一致）:
    // let bad = if true { 1 } else { "one" };
}
