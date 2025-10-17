
pub struct BlockChain {
    vec: Vec<Block>,
}

impl BlockChain {
    pub fn new() -> BlockChain {
        BlockChain { vec: Vec::new() }
    }

    pub fn get(&self) -> Vec<Block> {
        self.vec.clone()
    }

    pub fn push(&mut self, block: Block) {
        self.vec.push(block);
    }
}
#[derive(Clone)]
pub struct Block {
    data: Vec<Data>,
    hash: String,
    block_number: u64,
    previous_hash: String,
}

impl Block {
    pub fn new(data: Vec<Data>, hash: String, block_number: u64, previous_hash: String) -> Block {

        Self {
            block_number,
            data,
            previous_hash,
            hash,
        }
    }

    pub fn hash(&self) -> String {
        self.hash.clone()
    }

}

#[derive(Debug)]
#[derive(Clone)]
pub struct Data {
    from: String,
    to: String,
    message: String,
    amount: f64,
}

impl Data {
    pub fn new(from: String, to: String, message: String, amount: f64) -> Data {
        Data {
            from,
            to,
            message,
            amount
        }
    }

}

