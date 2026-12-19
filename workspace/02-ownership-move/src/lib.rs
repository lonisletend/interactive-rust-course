//! 第 02 课练习：所有权、移动语义、部分移动与 RAII
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 02` 验证。

/// 任务 1：消费一个 `String`，在末尾追加 `suffix`，并将新所有权返回给调用方。
pub fn append_and_return(mut text: String, suffix: &str) -> String {
    // let _ = (text, suffix);
    // todo!("消费 text，追加 suffix 并返回")
    text.push_str(suffix);
    text
}

/// 任务 2：接收一个 `Vec<String>` 的所有权，将每个字符串转为大写，
/// 返回转换后的新 `Vec<String>`（尽量原地修改已有 Vec，避免不必要的整体克隆）。
pub fn uppercase_all(mut items: Vec<String>) -> Vec<String> {
    // let _ = items;
    // todo!("消费 Vec<String>，将元素转为大写并返回")
    for item in &mut items {
        *item = item.to_uppercase();
    }
    items
}

#[derive(Debug, PartialEq, Eq)]
pub struct Packet {
    pub seq: u32,
    pub payload: String,
}

/// 任务 3：部分移动与解构
/// 从 `Packet` 中拆出 `(seq, payload_len, payload)`，
/// 注意不要对 `payload` 做 `.clone()`，请合理安排求长度与移动的顺序。
pub fn unpack_packet(packet: Packet) -> (u32, usize, String) {
    // let _ = packet;
    // todo!("不克隆 payload，返回 (seq, payload字节长度, payload)")
    (packet.seq, (&packet.payload).len(), packet.payload)
}

/// 任务 4：使用 `std::mem::take`（或 `std::mem::replace`）从可变引用中“掏出”所有权。
/// 将 `slot` 中现有的字符串返回给调用方，同时把 `slot` 重置为空字符串。
pub fn take_message(slot: &mut String) -> String {
    // let _ = slot;
    // todo!("用 std::mem::take 取出 slot 的所有权并留空")
    let str = std::mem::take(slot);
    str
}
