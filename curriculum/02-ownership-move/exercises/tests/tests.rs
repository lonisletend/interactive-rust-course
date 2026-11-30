use lesson02_exercises::{Packet, append_and_return, take_message, unpack_packet, uppercase_all};

#[test]
fn test_append_and_return() {
    let s = String::from("hello");
    let out = append_and_return(s, ", rust");
    assert_eq!(out, "hello, rust");
}

#[test]
fn test_uppercase_all() {
    let input = vec![String::from("rust"), String::from("2024")];
    assert_eq!(
        uppercase_all(input),
        vec![String::from("RUST"), String::from("2024")]
    );
    assert_eq!(uppercase_all(vec![]), Vec::<String>::new());
}

#[test]
fn test_unpack_packet() {
    let p = Packet {
        seq: 42,
        payload: String::from("ping"),
    };
    let (seq, len, payload) = unpack_packet(p);
    assert_eq!(seq, 42);
    assert_eq!(len, 4);
    assert_eq!(payload, "ping");
}

#[test]
fn test_take_message() {
    let mut slot = String::from("secret");
    let taken = take_message(&mut slot);
    assert_eq!(taken, "secret");
    assert!(slot.is_empty());
}
