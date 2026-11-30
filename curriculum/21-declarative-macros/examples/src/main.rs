/// 1. 带容量预估与尾随逗号支持的 HashMap 字面量宏
macro_rules! hash_map {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let cap = <[()]>::len(&[ $( hash_map!(@unit $k) ),* ]);
        let mut map = ::std::collections::HashMap::with_capacity(cap);
        $(
            map.insert($k, $v);
        )*
        map
    }};
    // 内部辅助规则：把任意表达式替换成零大小的 ()，用于编译期计数
    (@unit $_:expr) => { () };
}

/// 2. 消除 Newtype 样板代码的声明宏
macro_rules! impl_newtype_add {
    ($vis:vis $name:ident ($inner:ty)) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        $vis struct $name(pub $inner);

        impl ::core::ops::Add for $name {
            type Output = Self;
            fn add(self, rhs: Self) -> Self::Output {
                Self(self.0 + rhs.0)
            }
        }
    };
}

impl_newtype_add!(pub Millis(u64));

/// 3. 宏卫生性演示：宏内 `let tmp` 与调用方 `let tmp` 互不干扰
macro_rules! double_hygienic {
    ($val:expr) => {{
        let tmp = $val;
        tmp + tmp
    }};
}

// [反例] 宏卫生性阻止宏内部隐式访问调用方的未传入变量：
// macro_rules! bad_implicit_capture {
//     () => {
//         secret + 1 // 编译错误：cannot find value `secret` in this scope
//     };
// }

/// 4. TT Muncher 风格管道宏：将表达式依次喂给后续函数或闭包
macro_rules! pipeline {
    ($val:expr) => {
        $val
    };
    ($val:expr => $func:expr $(=> $rest:expr)*) => {{
        let f = $func;
        pipeline!(f($val) $(=> $rest)*)
    }};
}

fn main() {
    println!("--- 1. hash_map! 重复匹配 + 编译期容量预估 ---");
    let scores = hash_map! {
        "alice" => 95,
        "bob" => 88,
        "charlie" => 92,
    };
    println!("scores = {scores:?} (len={})", scores.len());

    println!("\n--- 2. impl_newtype_add! 消除样板代码 ---");
    let total = Millis(120) + Millis(380);
    println!("total = {total:?}");

    println!("\n--- 3. 宏卫生性（Hygiene）验证 ---");
    let tmp = 100;
    let doubled = double_hygienic!(tmp + 5);
    println!("调用方 tmp 仍为 {tmp}，double_hygienic!(tmp + 5) = {doubled}");

    // [反例] 若取消注释 bad_implicit_capture!，即使此处定义了 `let secret = 41;` 仍无法编译：
    // let secret = 41;
    // println!("{}", bad_implicit_capture!());

    println!("\n--- 4. TT Muncher 管道宏 ---");
    let f = "  rust 2024 macros  "; // 变量故意命名为 f，验证与宏内 `let f` 卫生隔离
    let formatted = pipeline!(
        f
        => str::trim
        => str::to_uppercase
        => |s: String| format!("[{s}]")
    );
    println!("pipeline 结果: {formatted}");
}
