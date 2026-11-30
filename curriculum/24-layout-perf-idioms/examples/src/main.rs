use std::borrow::Cow;
use std::hint::black_box;
use std::mem::{align_of, offset_of, size_of};
use std::num::NonZeroU64;
use std::time::Instant;

#[repr(C)]
#[allow(dead_code)]
struct BadCLayout {
    a: u8,
    b: u64,
    c: u8,
}

#[repr(C)]
#[allow(dead_code)]
struct GoodCLayout {
    b: u64,
    a: u8,
    c: u8,
}

#[allow(dead_code)]
struct DefaultRustLayout {
    a: u8,
    b: u64,
    c: u8,
}

#[allow(dead_code, clippy::large_enum_variant)]
enum BloatedEvent {
    Tick(u64),
    Snapshot([u8; 1024]),
}

#[allow(dead_code)]
enum SlimEvent {
    Tick(u64),
    Snapshot(Box<[u8; 1024]>),
}

/// 零拷贝优先：无特殊字符时直接借用原字符串，绝不分配 String
fn escape_html_minimal(input: &str) -> Cow<'_, str> {
    if !input.contains(['<', '>', '&']) {
        return Cow::Borrowed(input);
    }
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(ch),
        }
    }
    Cow::Owned(out)
}

fn count_growths(n: usize, prealloc: bool) -> usize {
    let mut v = if prealloc {
        Vec::with_capacity(n)
    } else {
        Vec::new()
    };
    let mut growths = 0;
    let mut prev_cap = v.capacity();
    for i in 0..n {
        v.push(i);
        if v.capacity() != prev_cap {
            growths += 1;
            prev_cap = v.capacity();
        }
    }
    growths
}

fn main() {
    println!("--- 1. 对齐、Padding 与 offset_of! ---");
    println!(
        "BadCLayout:  size={}, align={}, offsets=(a:{}, b:{}, c:{})",
        size_of::<BadCLayout>(),
        align_of::<BadCLayout>(),
        offset_of!(BadCLayout, a),
        offset_of!(BadCLayout, b),
        offset_of!(BadCLayout, c),
    );
    println!(
        "GoodCLayout: size={}, align={}, offsets=(b:{}, a:{}, c:{})",
        size_of::<GoodCLayout>(),
        align_of::<GoodCLayout>(),
        offset_of!(GoodCLayout, b),
        offset_of!(GoodCLayout, a),
        offset_of!(GoodCLayout, c),
    );
    println!(
        "DefaultRustLayout (自动重排): size={}, align={}",
        size_of::<DefaultRustLayout>(),
        align_of::<DefaultRustLayout>()
    );
    println!(
        "Niche Optimization: size_of::<Option<NonZeroU64>>() = {} (与 u64 等大)",
        size_of::<Option<NonZeroU64>>()
    );

    println!("\n--- 2. 大枚举变体装箱瘦身 ---");
    println!(
        "BloatedEvent = {} bytes vs SlimEvent = {} bytes",
        size_of::<BloatedEvent>(),
        size_of::<SlimEvent>()
    );

    println!("\n--- 3. Cow<'_, str> 零拷贝验证 ---");
    let clean = escape_html_minimal("plain text without html");
    let dirty = escape_html_minimal("a < b & c > d");
    println!(
        "clean -> is_borrowed={}, value={clean:?}",
        matches!(clean, Cow::Borrowed(_))
    );
    println!(
        "dirty -> is_borrowed={}, value={dirty:?}",
        matches!(dirty, Cow::Borrowed(_))
    );

    println!("\n--- 4. Vec::with_capacity 避免扩容重分配 ---");
    println!(
        "push 10_000 次: Vec::new 触发扩容 {} 次 vs with_capacity 触发扩容 {} 次",
        count_growths(10_000, false),
        count_growths(10_000, true)
    );

    println!("\n--- 5. 使用 std::hint::black_box 做可靠计时 ---");
    let n = black_box(100_000_u64);
    let start = Instant::now();
    let mut sum = 0_u64;
    for i in 0..n {
        sum = sum.wrapping_add(black_box(i).wrapping_mul(i));
    }
    let result = black_box(sum);
    println!("sum = {result}, elapsed = {:?}", start.elapsed());

    // [反例] 如果不加 black_box，编译器在 --release 下会把常量循环直接常量折叠成一行结果：
    // let mut naive_sum = 0_u64;
    // for i in 0..100_000_u64 { naive_sum = naive_sum.wrapping_add(i.wrapping_mul(i)); }
    // // 测出来可能是 0ns，完全失真！
}
