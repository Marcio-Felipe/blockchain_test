mod blockchain;
mod utils;
mod rustcoin;

use sha2::{Digest, Sha256};
use crate::blockchain::{Block, BlockChain, Data};
use crate::rustcoin::RustCoin;

pub async fn init() {
    const MINER_CODE_FOND: &str = "1234";
    let mut blockchain: BlockChain = BlockChain::new();

    let mut rust_coin = RustCoin::new();
    let mut block_number: u64 = 0;

    loop {
        let try_mine_me = utils::input();
        let mut data_to_mine: Vec<Data> = Vec::new();

        let data = Data::new(
            "user.1".to_string(),
            "usertwo".to_string(),
            "Hello blockchain".to_string(),
            0.0,
        );

        data_to_mine.push(data.clone());

        match try_mine_me {
            Ok(ref mine) => {
                // check miner authorization
                if mine == MINER_CODE_FOND {
                    let mut hasher = Sha256::new();
                    hasher.update(format!(
                        "{}{:?}{}",
                        block_number,
                        data,
                        utils::previous_hash(block_number, &blockchain.get())
                    ));

                    let result = hasher.finalize();
                    let hash = hex::encode(result);

                    let block = Block::new(
                        data_to_mine,
                        hash,
                        block_number,
                        utils::previous_hash(block_number, &blockchain.get()),
                    );

                    block_number += 1;
                    blockchain.push(block);

                    println!("🟩 Block #{} mined successfully!", block_number);
                    rust_coin.drop();
                } else {
                    eprintln!("⛔ Invalid miner code: access denied.");
                }
            }
            Err(ref e) => {
                eprintln!("❌ Error during mining: {:?}", e);
            }
        }
    }
}
