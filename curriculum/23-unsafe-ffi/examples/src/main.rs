use std::ffi::{CStr, CString, c_char, c_int};
use std::slice;

// 1. Rust 2024 新语法：外部函数块必须显式标注 `unsafe extern "C"`
unsafe extern "C" {
    fn abs(input: c_int) -> c_int;
    fn strlen(s: *const c_char) -> usize;
}

// 2. Rust 2024 新语法：禁用符号名修饰必须写成 `#[unsafe(no_mangle)]`
#[unsafe(no_mangle)]
pub extern "C" fn rust_add_c_abi(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

/// Rust 2024 新规（`unsafe_op_in_unsafe_fn`）：
/// 即使函数本身标了 `unsafe fn`，内部执行 unsafe 操作也必须显式包裹 `unsafe { ... }`！
///
/// # Safety
/// `ptr` 必须非空、正确对齐、指向一个已初始化且生命周期覆盖本次调用的 `i32`。
unsafe fn read_raw_i32(ptr: *const i32) -> i32 {
    // [反例] 在 Rust 2024 中，直接写 `*ptr` 而不加 `unsafe { ... }` 会触发
    // `unsafe_op_in_unsafe_fn` 告警（配合 -D warnings 直接编译失败）！
    // *ptr

    // SAFETY: 调用方已根据 # Safety 契约保证 ptr 非空、对齐且指向有效 i32。
    unsafe { *ptr }
}

/// 经典安全抽象（Sound Abstraction）：在内部使用 unsafe，对外暴露 100% Safe API
fn split_at_mut_custom<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = values.len();
    assert!(mid <= len, "mid ({mid}) out of bounds for len ({len})");

    let ptr = values.as_mut_ptr();

    // SAFETY:
    // 1. `mid <= len` 已通过上方 assert 保证；
    // 2. `ptr` 来自合法切片 `values`，非空且对齐（即使 len == 0 亦然）；
    // 3. `[0..mid)` 与 `[mid..len)` 内存区间完全不相交，满足 `&mut` 独占借用规则；
    // 4. 返回的两个切片生命周期均绑定到输入 `values`。
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    println!("--- 1. 裸指针创建（Safe）与解引用（Unsafe）---");
    let mut num = 41_i32;
    // 使用 &raw const / &raw mut 直接构造裸指针，避免不必要的中间借用
    let r_const: *const i32 = &raw const num;
    let r_mut: *mut i32 = &raw mut num;

    // SAFETY: r_mut 指向当前栈上有效的局部变量 num，此时无任何活跃引用与之冲突。
    unsafe {
        *r_mut += 1;
    }
    // SAFETY: r_const 指向同一有效的局部变量 num，写入已完成。
    let val = unsafe { read_raw_i32(r_const) };
    println!("通过裸指针修改并读取 num = {val}");

    // [反例] unsafe 块绝不会关闭借用检查器！取消注释观察 E0502：
    // unsafe {
    //     let r1 = &num;
    //     let r2 = &mut num;
    //     println!("{r1} {r2}");
    // }

    println!("\n--- 2. 安全抽象封装 split_at_mut_custom ---");
    let mut data = [10, 20, 30, 40, 50];
    let (left, right) = split_at_mut_custom(&mut data, 2);
    left[0] = 99;
    right[0] = 88;
    println!("修改后的切片: {data:?}");

    println!("\n--- 3. Rust 2024 FFI：调用 C 标准库函数 ---");
    // SAFETY: -42 不是 i32::MIN，libc abs 不会发生有符号溢出。
    let abs_val = unsafe { abs(-42) };
    println!("libc abs(-42) = {abs_val}");

    // 务必把 CString 绑定到具名变量，确保其生命周期覆盖整个 FFI 调用！
    let greeting = CString::new("Hello, Rust 2024 FFI!").expect("不含内部 NUL 字节");
    // SAFETY: greeting.as_ptr() 指向有效的以 '\0' 结尾的 C 字符串，且 greeting 尚未释放。
    let c_len = unsafe { strlen(greeting.as_ptr()) };
    // SAFETY: 同上，且构造出的 CStr 借用不超出 greeting 生命周期。
    let roundtrip = unsafe { CStr::from_ptr(greeting.as_ptr()) }
        .to_str()
        .expect("合法 UTF-8");
    println!("libc strlen(\"{roundtrip}\") = {c_len}");

    println!("\n--- 4. 导出 C ABI 函数 ---");
    println!("rust_add_c_abi(19, 23) = {}", rust_add_c_abi(19, 23));
}
