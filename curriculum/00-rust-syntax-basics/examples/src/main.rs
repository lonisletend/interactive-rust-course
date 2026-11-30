mod math {
    /// 公开函数：供模块外部调用
    pub fn clamp(val: i32, lo: i32, hi: i32) -> i32 {
        if val < lo {
            lo
        } else if val > hi {
            hi
        } else {
            val
        }
    }

    // 私有函数：仅限 math 模块及子模块内部可见
    fn square(x: i32) -> i32 {
        x * x
    }

    pub fn sum_of_squares(a: i32, b: i32) -> i32 {
        square(a) + square(b)
    }
}

use crate::math::{clamp, sum_of_squares};

/// 演示函数签名与元组返回值
fn div_rem(dividend: i32, divisor: i32) -> (i32, i32) {
    (dividend / divisor, dividend % divisor)
}

fn main() {
    println!("--- 1. 标量类型与数字字面量 ---");
    let million: u64 = 1_000_000;
    let hex_byte: u8 = 0xff;
    let ascii_a: u8 = b'A';
    let temp_c: f64 = 36.6;
    let crab: char = '🦀';
    let is_ready: bool = true;
    println!(
        "million={million}, hex={hex_byte}, b'A'={ascii_a}, temp={temp_c:.1}, char={crab} ({} bytes in UTF-8), ready={is_ready}",
        crab.len_utf8()
    );

    println!("\n--- 2. 元组解构与定长数组 ---");
    let (q, r) = div_rem(17, 5);
    println!("17 / 5 = {q} ... {r}");

    let zeros = [0; 4];
    let nums: [i32; 5] = [10, 20, 30, 40, 50];
    println!("zeros={zeros:?}, nums={nums:?}, nums[2]={}", nums[2]);

    println!("\n--- 3. 区间 Range 与控制流 ---");
    let mut half_open = 0;
    for i in 0..5 {
        half_open += i; // 0 + 1 + 2 + 3 + 4 = 10
    }
    let mut inclusive = 0;
    for i in 0..=5 {
        inclusive += i; // 0 + 1 + 2 + 3 + 4 + 5 = 15
    }
    println!("sum(0..5)={half_open}, sum(0..=5)={inclusive}");

    print!("倒序 (1..=3).rev():");
    for n in (1..=3).rev() {
        print!(" {n}");
    }
    println!();

    for (idx, val) in nums.iter().enumerate() {
        if idx == 2 {
            println!("enumerate 命中 idx={idx}, val={val}");
        }
    }

    println!("\n--- 4. 模块可见性与 format! ---");
    let badge = format!(
        "clamped={}, sum_sq={}",
        clamp(120, 0, 100),
        sum_of_squares(3, 4)
    );
    println!("{badge}");

    // [反例 1] 取消注释观察 E0308（Rust 没有隐式真值转换）:
    // if 1 { println!("not allowed"); }

    // [反例 2] 取消注释观察 E0603（调用私有函数编译报错）:
    // let _ = math::square(3);

    // [反例 3] 取消注释观察 char vs &str 区别:
    // let c: char = "A";
}
