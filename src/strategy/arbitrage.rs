use std::os::raw;

use rust_decimal::Decimal;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::{
    config::constants::{MAX_QUOTE_AGE_MS, MIN_PROFIT_THRESHOLD, TRADING_FEE_PERCENT},
    types::common::{ArbitrageOpportunity, Quote},
};

pub fn detect_arbitrage(quotes: &[Quote]) -> Option<ArbitrageOpportunity> {
    if quotes.len() < 2 {
        return None;
    }
    let now = current_timestamp();
    let fresh_quotes: Vec<&Quote> = quotes
        .iter()
        .filter(|q| now - q.timestamp <= MAX_QUOTE_AGE_MS)
        .collect();
    let mut best_buy = &quotes[0];
    let mut best_sell = &quotes[0];

    for quote in fresh_quotes {
        println!(
            "{} {} age={}s",
            quote.exchange,
            quote.symbol,
            current_timestamp() - quote.timestamp
        );
        if quote.ask < best_buy.ask {
            best_buy = quote;
        }

        if quote.bid > best_sell.bid {
            best_sell = quote;
        }
    }

    if best_buy.exchange == best_sell.exchange {
        return None; // No arbitrage if both quotes are from the same exchange
    }

    let raw_spread = best_sell.bid - best_buy.ask;
    let buy_fee = best_buy.ask * TRADING_FEE_PERCENT;
    let sell_fee = best_sell.bid * TRADING_FEE_PERCENT;
    let net_profit = raw_spread - buy_fee - sell_fee;

    if net_profit > MIN_PROFIT_THRESHOLD {
        Some(ArbitrageOpportunity {
            buy_exchange: best_buy.exchange.clone(),
            sell_exchange: best_sell.exchange.clone(),
            symbol: best_buy.symbol.clone(),
            buy_price: best_buy.ask,
            sell_price: best_sell.bid,
            spread: net_profit,
        })
    } else {
        None
    }
}

pub fn current_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
