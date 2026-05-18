use rust_decimal::Decimal;

#[derive(Debug)]
pub struct Portfolio {
    pub usdt_balance: Decimal,
    pub btc_balance: Decimal,
    pub realized_pnl: Decimal,
}

impl Portfolio {

    pub fn new(initial_usdt: Decimal) -> Self {
        Self {
            usdt_balance: initial_usdt,
            btc_balance: Decimal::ZERO,
            realized_pnl: Decimal::ZERO,
        }
    }
}