pub struct RustCoin {
    total_supply: u128
}
impl RustCoin {
    pub fn new() -> RustCoin {
        let total_supply = 1000000;

        RustCoin {
            total_supply
        }
    }

    pub fn drop (&mut self) {
        self.total_supply -= 500;
    }

}