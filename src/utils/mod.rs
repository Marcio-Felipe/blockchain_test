use crate::blockchain::Block;
use std::io::{self, Write};

pub fn input() -> io::Result<String> {
    print!("{}", "Try mine me!!!");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

pub fn previous_hash(block_number: u64, blocks: &Vec<Block>) -> String {
    if block_number == 0 {
        return "0x".to_string();
    }

    blocks.last().unwrap().hash()
}
