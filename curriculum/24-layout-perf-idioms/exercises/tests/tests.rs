use std::borrow::Cow;
use std::mem::{align_of, size_of};

use lesson24_exercises::{
    CompactPacket, TelemetryEvent, bench_sum_squares, format_csv_into, normalize_whitespace,
    parse_kv_lines,
};

#[test]
fn test_compact_packet_layout() {
    assert_eq!(align_of::<CompactPacket>(), 8);
    assert_eq!(
        size_of::<CompactPacket>(),
        24,
        "请重排 #[repr(C)] 字段顺序，消除多余 padding 使总大小降为 24 字节"
    );

    let pkt = CompactPacket {
        header_tag: 0xAB,
        timestamp_ns: 1_700_000_000,
        flags: 0x03,
        seq: 42,
        reserved: 0,
        checksum: 0xBEEF,
        payload_len: 512,
    };
    assert_eq!(pkt.header_tag, 0xAB);
    assert_eq!(pkt.timestamp_ns, 1_700_000_000);
    assert_eq!(pkt.seq, 42);
    assert_eq!(pkt.checksum, 0xBEEF);
    assert_eq!(pkt.payload_len, 512);
}

#[test]
fn test_normalize_whitespace_zero_copy() {
    // 已规整输入：必须零拷贝 Borrowed！
    let already_clean = "hello rust 2024";
    let res1 = normalize_whitespace(already_clean);
    assert!(
        matches!(res1, Cow::Borrowed(_)),
        "已规整字符串应零拷贝返回 Cow::Borrowed"
    );
    assert_eq!(res1, "hello rust 2024");

    let empty = normalize_whitespace("");
    assert!(matches!(empty, Cow::Borrowed(_)));
    assert_eq!(empty, "");

    // 需要清洗的输入：应正确归一化并返回 Owned
    let messy = "  hello\t\t  rust\n\r  2024  ";
    let res2 = normalize_whitespace(messy);
    assert!(matches!(res2, Cow::Owned(_)));
    assert_eq!(res2, "hello rust 2024");

    // 仅含空白字符：归一化为空串
    assert_eq!(normalize_whitespace("   \t\n  "), "");
}

#[test]
fn test_parse_kv_lines_and_buffer_reuse() {
    let raw = "\n# comment line\n host = 127.0.0.1 \n  port=8080\ninvalid_line\n =empty_key\nmode = release # keep\n";
    let pairs = parse_kv_lines(raw);
    assert_eq!(
        pairs,
        vec![
            ("host", "127.0.0.1"),
            ("port", "8080"),
            ("mode", "release # keep"),
        ]
    );

    // 验证缓冲区复用：预先留出足够容量后，多次调用不发生重新分配（堆地址不变）
    let mut buf = String::with_capacity(256);
    let initial_ptr = buf.as_ptr();

    format_csv_into(&pairs, &mut buf);
    assert_eq!(
        buf,
        "host,127.0.0.1\nport,8080\nmode,release # keep\n"
    );
    assert_eq!(buf.as_ptr(), initial_ptr, "应复用已有容量而不重分配");

    format_csv_into(&[("a", "1"), ("b", "2")], &mut buf);
    assert_eq!(buf, "a,1\nb,2\n");
    assert_eq!(buf.as_ptr(), initial_ptr, "二次写入也应复用原缓冲区");
}

#[test]
fn test_slim_enum_and_bench_helper() {
    assert!(
        size_of::<TelemetryEvent>() <= 32,
        "TelemetryEvent 体积应 <= 32 字节（当前 {} 字节），请对 CrashDump 装箱",
        size_of::<TelemetryEvent>()
    );

    let hb = TelemetryEvent::Heartbeat(12345);
    let metric = TelemetryEvent::Metric {
        name: "cpu_pct",
        value: 42.5,
    };
    let dump = TelemetryEvent::crash_dump([0x5A; 1024]);

    assert_eq!(hb.payload_bytes(), 8);
    assert_eq!(metric.payload_bytes(), 15);
    assert_eq!(dump.payload_bytes(), 1024);

    // 验证 0^2 + 1^2 + 2^2 + 3^2 + 4^2 = 30
    let (sum, _elapsed) = bench_sum_squares(5, 10);
    assert_eq!(sum, 30);

    let (zero_sum, zero_dur) = bench_sum_squares(100, 0);
    assert_eq!(zero_sum, 0);
    assert_eq!(zero_dur, std::time::Duration::ZERO);
}
