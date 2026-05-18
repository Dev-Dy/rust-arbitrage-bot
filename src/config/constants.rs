use rust_decimal_macros::dec;

pub const TRADING_FEE_PERCENT: rust_decimal::Decimal = dec!(0.001); // 0.1% trading fee

pub const MIN_PROFIT_THRESHOLD: rust_decimal::Decimal = dec!(5); // Minimum profit threshold (0.05%)

pub const MAX_QUOTE_AGE_MS: u64 = 2; // Maximum age of quotes in milliseconds
