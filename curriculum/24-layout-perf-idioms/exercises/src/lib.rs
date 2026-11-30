//! 第 24 课练习：内存布局优化、零拷贝 `Cow`、缓冲区复用与地道性能实践
//!
//! 请完成以下 4 个性能优化任务，完成后运行 `verify_exercise.sh 24` 验证。

use std::borrow::Cow;
use std::time::Duration;

/// 任务 1：优化 `#[repr(C)]` 结构体字段排列以消除多余 Padding
///
/// 约束：
/// - 必须保留 `#[repr(C)]` 与全部 7 个公有字段名称及类型；
/// - 当前字段顺序由于对齐填充占用了 32 字节，请重新排列字段顺序，
///   使其在 64 位平台上压缩至 **24 字节**（`align_of == 8`）。
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompactPacket {
    pub header_tag: u8,
    pub timestamp_ns: u64,
    pub flags: u8,
    pub seq: u32,
    pub reserved: u8,
    pub checksum: u16,
    pub payload_len: u32,
}

/// 任务 2：使用 `Cow<'a, str>` 实现零拷贝优先的空白归一化
///
/// 规则：
/// - 去除首尾所有 ASCII 空白字符（`' '`, `'\t'`, `'\n'`, `'\r'` 等，`is_ascii_whitespace()`）；
/// - 将中间连续的 ASCII 空白折叠为单个普通空格 `' '`；
/// - **零拷贝关键约束**：如果输入 `input` 本身已经满足上述规范（例如 `""`、`"hello"`、`"hello rust 2024"`），
///   **必须返回 `Cow::Borrowed(input)`**，不得产生任何堆分配！
/// - 仅当确实需要裁剪或折叠空白时，才分配并返回 `Cow::Owned(...)`。
pub fn normalize_whitespace(input: &str) -> Cow<'_, str> {
    let _ = input;
    todo!("先快速扫描判断是否已规整；已规整直接 Cow::Borrowed，否则单次分配 Cow::Owned")
}

/// 任务 3a：零拷贝解析多行 `key = value` 文本
///
/// 规则：
/// - 按行遍历 `text`；
/// - 忽略 `trim()` 后为空或以 `'#'` 开头的注释行；
/// - 用 `split_once('=')` 拆分键值对，对 `key` 和 `value` 分别 `trim()`；
/// - 若行内不含 `'='` 或 `key` 为空则忽略；
/// - 返回直接借用自 `text` 的 `Vec<(&str, &str)>`（无 `String` 堆分配）。
pub fn parse_kv_lines(text: &str) -> Vec<(&str, &str)> {
    let _ = text;
    todo!("零拷贝解析 key=value 文本行")
}

/// 任务 3b：复用调用方缓冲区写入 CSV，避免反复重新分配
///
/// 规则：
/// - 先清空 `buf`（保留已有堆容量！）；
/// - 预先计算所需总字节数并调用 `buf.reserve(...)`；
/// - 按 `"{k},{v}\n"` 格式将 `rows` 依次追加到 `buf` 中。
pub fn format_csv_into(rows: &[(&str, &str)], buf: &mut String) {
    let _ = (rows, buf);
    todo!("清空并复用 buf，预留容量后写入 key,value\\n")
}

/// 任务 4a：为包含冷路径大变体的枚举瘦身
///
/// 当前 `CrashDump([u8; 1024])` 直接内联在枚举中，导致整个 `TelemetryEvent` 体积超过 1024 字节！
/// 请将其优化为堆装箱（`Box<[u8; 1024]>`），使 `size_of::<TelemetryEvent>() <= 32` 字节，
/// 并实现 `crash_dump` 构造函数与 `payload_bytes` 方法。
#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum TelemetryEvent {
    Heartbeat(u64),
    Metric { name: &'static str, value: f64 },
    CrashDump([u8; 1024]),
}

impl TelemetryEvent {
    pub fn crash_dump(data: [u8; 1024]) -> Self {
        let _ = data;
        todo!("构造装箱后的 CrashDump 变体")
    }

    /// 返回事件逻辑载荷大小：
    /// - `Heartbeat(_)` -> `8`
    /// - `Metric { name, .. }` -> `name.len() + 8`
    /// - `CrashDump(buf)` -> `buf.len()`（即 1024）
    pub fn payload_bytes(&self) -> usize {
        let _ = self;
        todo!("返回各变体的逻辑载荷字节数")
    }
}

/// 任务 4b：使用 `std::hint::black_box` 与 `std::time::Instant` 的简易基准辅助函数
///
/// - 若 `iters == 0`，返回 `(0, Duration::ZERO)`；
/// - 否则执行 `iters` 轮循环，每轮计算 `0..black_box(n)` 的平方和
///   （使用 `wrapping_mul` 与 `wrapping_add` 防止溢出，并用 `black_box` 防止编译器消除循环）；
/// - 返回最后一轮计算结果与总耗时 `(last_sum, elapsed)`。
pub fn bench_sum_squares(n: u64, iters: u32) -> (u64, Duration) {
    let _ = (n, iters);
    todo!("使用 Instant 与 std::hint::black_box 计时计算平方和")
}
