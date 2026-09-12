use std::env;
use std::process::ExitCode;

use rlp_encoder::{parse, to_hex};

const HELP: &str = "\
rlpenc - encode nested byte arrays as RLP hex

usage:
    rlpenc 0x01,0x02,0x03
    rlpenc \"[0x01,[0x02,0x03]]\"

tokens are 0x prefixed hex bytes; brackets build nested lists.
output is a single 0x prefixed hex string on stdout.";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("{HELP}");
        return ExitCode::from(2);
    }
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{HELP}");
        return ExitCode::SUCCESS;
    }
    let input = args.join(" ");
    match parse(&input) {
        Ok(item) => {
            println!("{}", to_hex(&item.encode()));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("rlpenc: {err}");
            ExitCode::from(1)
        }
    }
}
