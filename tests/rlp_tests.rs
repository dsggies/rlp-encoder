use rlp_encoder::{decode_hex, parse, to_hex, Item};

fn encode(input: &str) -> String {
    to_hex(&parse(input).expect("parse").encode())
}

#[test]
fn single_low_byte_is_bare() {
    assert_eq!(encode("0x01"), "0x01");
    assert_eq!(encode("0x7f"), "0x7f");
}

#[test]
fn high_byte_gets_prefix() {
    assert_eq!(encode("0x80"), "0x8180");
    assert_eq!(encode("0xff"), "0x81ff");
}

#[test]
fn short_list_matches_known_vector() {
    assert_eq!(encode("0x636174,0x646f67"), "0xc88363617483646f67");
}

#[test]
fn flat_byte_list() {
    assert_eq!(encode("0x01,0x02,0x03"), "0xc3010203");
}

#[test]
fn empty_list() {
    assert_eq!(encode("[]"), "0xc0");
    assert_eq!(encode("[ ]"), "0xc0");
}

#[test]
fn nested_list() {
    assert_eq!(encode("[0x01,[0x02,0x03]]"), "0xc401c20203");
}

#[test]
fn whitespace_is_ignored() {
    assert_eq!(encode(" 0x01 , 0x02 "), "0xc20102");
}

#[test]
fn hex_helpers_roundtrip() {
    let bytes = decode_hex("0xdeadBEEF").expect("hex");
    assert_eq!(bytes, vec![0xde, 0xad, 0xbe, 0xef]);
    assert_eq!(to_hex(&bytes), "0xdeadbeef");
}

#[test]
fn odd_hex_is_rejected() {
    assert!(decode_hex("0xabc").is_err());
}

#[test]
fn invalid_hex_is_rejected() {
    assert!(decode_hex("0xzz").is_err());
}

#[test]
fn trailing_input_is_rejected() {
    assert!(parse("0x01]").is_err());
}

#[test]
fn empty_input_is_rejected() {
    assert!(parse("   ").is_err());
}

#[test]
fn item_encoding_is_public() {
    let item = Item::List(vec![Item::Bytes(vec![0x01])]);
    assert_eq!(to_hex(&item.encode()), "0xc101");
}
