//! 第 21 课练习：声明宏（`macro_rules!`）、卫生性、编译期计数与样板消除
//!
//! 请实现以下 4 个导出宏，完成后运行 `verify_exercise.sh 21` 验证。
//! 提示：导出宏在集成测试（外部 crate 视角）中被调用，请务必使用
//! `::std::...` / `::core::...` / `$crate::...` 等完整路径！

/// 任务 1：`str_map!` 宏
///
/// 构造一个 `::std::collections::HashMap<String, String>`：
/// - 支持空调用：`str_map!{}` 返回空 `HashMap`
/// - 支持任意多组 `key => value`，键和值可以是任意实现 `Into<String>` 的表达式（如 `&str` 或 `String`）
/// - 支持可选尾随逗号
#[macro_export]
macro_rules! str_map {
    ($($tt:tt)*) => {{
        let _ = stringify!($($tt)*);
        let map: ::std::collections::HashMap<String, String> =
            todo!("实现 str_map! 宏，返回 HashMap<String, String>");
        map
    }};
}

/// 任务 2：`count_args!` 宏
///
/// 在编译期计算传入表达式的个数并返回 `usize`：
/// - `count_args!()` -> `0`
/// - `count_args!(1, 2, 3)` -> `3`
/// - 支持可选尾随逗号：`count_args!("a", "b",)` -> `2`
/// - 要求结果可在 `const fn` / 常量上下文中求值（不要使用 `vec!`）
#[macro_export]
macro_rules! count_args {
    ($($tt:tt)*) => {{
        let _ = stringify!($($tt)*);
        let n: usize = panic!("not yet implemented: 实现编译期常量求值的 count_args! 宏");
        n
    }};
}

/// 任务 3：`pipe!` 宏（TT Muncher 递归管道 + 卫生性）
///
/// 将初始值按 `=>` 链式传递给后续函数或闭包：
/// - `pipe!(val)` -> `val`
/// - `pipe!(val => f1 => f2)` -> 先将 `val` 传给 `f1`，再把结果传给 `f2`
/// - 支持函数路径（如 `str::trim`）与闭包（如 `|x| x + 1`）
/// - 支持可选尾随逗号，且宏内临时变量不得与调用方变量冲突（卫生性）
#[macro_export]
macro_rules! pipe {
    ($($tt:tt)*) => {{
        let _ = stringify!($($tt)*);
        todo!("使用递归规则实现 pipe! 管道宏")
    }};
}

/// 任务 4：`define_id_type!` 宏（消除 Newtype ID 样板代码）
///
/// 用法：`define_id_type!(pub OrderId(u64));` 或 `define_id_type!(TenantId(u32));`
/// 要求为生成的元组结构体自动提供：
/// - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]`
/// - `pub const fn new(value: $inner) -> Self`
/// - `pub const fn get(self) -> $inner`
/// - `impl ::core::fmt::Display for $name`（直接格式化内部值）
/// - `impl ::core::convert::From<$inner> for $name`
#[macro_export]
macro_rules! define_id_type {
    ($vis:vis $name:ident ($inner:ty)) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis struct $name(pub $inner);

        impl $name {
            pub const fn new(_value: $inner) -> Self {
                panic!("not yet implemented: 实现 define_id_type! 生成的 new")
            }

            pub const fn get(self) -> $inner {
                panic!("not yet implemented: 实现 define_id_type! 生成的 get")
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, _f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                todo!("实现 define_id_type! 生成的 Display")
            }
        }

        impl ::core::convert::From<$inner> for $name {
            fn from(_value: $inner) -> Self {
                todo!("实现 define_id_type! 生成的 From")
            }
        }
    };
}
