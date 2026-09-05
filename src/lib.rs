//! Minimal RLP encoder for nested byte arrays.
//!
//! The parser accepts comma separated hex tokens and bracketed lists,
//! e.g. `0x01,[0x02,0x03]`. Encoding follows the Ethereum yellow paper.

use std::fmt;

/// Errors raised while parsing input or decoding hex tokens.
#[derive(Debug, PartialEq, Eq)]
pub enum RlpError {
    EmptyToken,
    OddHexLength(usize),
    InvalidHex(char),
    UnclosedList,
    TrailingInput,
}

impl fmt::Display for RlpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RlpError::EmptyToken => write!(f, "empty token"),
            RlpError::OddHexLength(n) => write!(f, "odd hex length {n}"),
            RlpError::InvalidHex(c) => write!(f, "invalid hex char {c:?}"),
            RlpError::UnclosedList => write!(f, "unclosed list"),
            RlpError::TrailingInput => write!(f, "trailing input"),
        }
    }
}

impl std::error::Error for RlpError {}

/// One RLP item: a byte string or an ordered list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

impl Item {
    /// Encode this item and return the raw bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_into(&mut out);
        out
    }

    fn encode_into(&self, out: &mut Vec<u8>) {
        match self {
            Item::Bytes(bytes) => encode_bytes(bytes, out),
            Item::List(items) => {
                let mut payload = Vec::new();
                for item in items {
                    item.encode_into(&mut payload);
                }
                encode_length(payload.len(), 0xc0, 0xf7, out);
                out.extend_from_slice(&payload);
            }
        }
    }
}

fn encode_bytes(bytes: &[u8], out: &mut Vec<u8>) {
    if bytes.len() == 1 && bytes[0] < 0x80 {
        out.push(bytes[0]);
        return;
    }
    encode_length(bytes.len(), 0x80, 0xb7, out);
    out.extend_from_slice(bytes);
}

fn encode_length(len: usize, short_offset: u8, long_base: u8, out: &mut Vec<u8>) {
    if len <= 55 {
        out.push(short_offset + len as u8);
        return;
    }
    let be = len.to_be_bytes();
    let start = be.iter().position(|&b| b != 0).unwrap_or(be.len() - 1);
    let slice = &be[start..];
    out.push(long_base + slice.len() as u8);
    out.extend_from_slice(slice);
}

/// Decode a `0x` prefixed hex string into raw bytes.
pub fn decode_hex(input: &str) -> Result<Vec<u8>, RlpError> {
    let body = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);
    if body.is_empty() {
        return Err(RlpError::EmptyToken);
    }
    if body.len() % 2 != 0 {
        return Err(RlpError::OddHexLength(body.len()));
    }
    let raw = body.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    let mut i = 0;
    while i < raw.len() {
        let hi = hex_value(raw[i])?;
        let lo = hex_value(raw[i + 1])?;
        out.push((hi << 4) | lo);
        i += 2;
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Result<u8, RlpError> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        b'A'..=b'F' => Ok(byte - b'A' + 10),
        other => Err(RlpError::InvalidHex(other as char)),
    }
}

/// Render bytes as a lowercase `0x` hex string.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Parse a token stream into a single RLP item.
///
/// Multiple top level tokens are wrapped into one list.
pub fn parse(input: &str) -> Result<Item, RlpError> {
    let mut parser = Parser::new(input);
    let first = parser.item()?;
    let mut items = vec![first];
    loop {
        parser.skip_ws();
        match parser.chars.get(parser.pos) {
            Some(',') => {
                parser.pos += 1;
                items.push(parser.item()?);
            }
            Some(_) => return Err(RlpError::TrailingInput),
            None => break,
        }
    }
    if items.len() == 1 {
        Ok(items.pop().unwrap())
    } else {
        Ok(Item::List(items))
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Self {
        Self { chars: input.chars().collect(), pos: 0 }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<char> {
        self.skip_ws();
        self.chars.get(self.pos).copied()
    }

    fn item(&mut self) -> Result<Item, RlpError> {
        match self.peek() {
            Some('[') => self.list(),
            Some(_) => self.bytes(),
            None => Err(RlpError::EmptyToken),
        }
    }

    fn list(&mut self) -> Result<Item, RlpError> {
        self.pos += 1;
        let mut items = Vec::new();
        loop {
            match self.peek() {
                Some(']') => {
                    self.pos += 1;
                    break;
                }
                Some(',') => self.pos += 1,
                Some(_) => items.push(self.item()?),
                None => return Err(RlpError::UnclosedList),
            }
        }
        Ok(Item::List(items))
    }

    fn bytes(&mut self) -> Result<Item, RlpError> {
        let start = self.pos;
        while self.pos < self.chars.len() {
            let ch = self.chars[self.pos];
            if ch == ',' || ch == ']' || ch == '[' || ch.is_whitespace() {
                break;
            }
            self.pos += 1;
        }
        if start == self.pos {
            return Err(RlpError::EmptyToken);
        }
        let token: String = self.chars[start..self.pos].iter().collect();
        Ok(Item::Bytes(decode_hex(&token)?))
    }
}
