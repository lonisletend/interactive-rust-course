pub fn append_and_return(mut text: String, suffix: &str) -> String {
    text.push_str(suffix);
    text
}

pub fn uppercase_all(mut items: Vec<String>) -> Vec<String> {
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

pub fn unpack_packet(packet: Packet) -> (u32, usize, String) {
    let seq = packet.seq;
    let payload = packet.payload;
    let len = payload.len();
    (seq, len, payload)
}

pub fn take_message(slot: &mut String) -> String {
    std::mem::take(slot)
}
