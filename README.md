# rlp-encoder

RLP encoder for nested byte arrays. Feed it hex tokens and it prints the RLP hex.

    cargo run --bin rlpenc -- 0x01,0x02,0x03
    # 0xc3010203

Brackets build nested lists:

    cargo run --bin rlpenc -- "[0x01,[0x02,0x03]]"
    # 0xc401c20203

Single bytes under 0x80 stay bare; everything else gets a length prefix.

    cargo test
