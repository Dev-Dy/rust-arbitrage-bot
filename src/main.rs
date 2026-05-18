mod config;
mod exchange;
mod strategy;
mod types;

use std::collections::HashMap;

use tokio::sync::mpsc;
use tracing::{error, info};

use exchange::{binance::start_binance_stream, bybit::start_bybit_stream};

use strategy::arbitrage::detect_arbitrage;

use types::common::Quote;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logger
    tracing_subscriber::fmt::init();

    info!("Starting arbitrage scanner...");

    // Shared async channel
    let (tx, mut rx) = mpsc::channel::<Quote>(1000);
    let binance_tx = tx.clone();
    let bybit_tx = tx.clone();
    // Spawn exchange websocket streams
    tokio::spawn(async move {
        if let Err(err) = start_binance_stream(binance_tx.clone()).await {
            error!("Binance stream error: {:?}", err);
        }
    });

    tokio::spawn(async move {
        if let Err(err) = start_bybit_stream(bybit_tx.clone()).await {
            error!("Bybit stream error: {:?}", err);
        }
    });

    // Store latest quotes from each exchange
    let mut latest_quotes: HashMap<String, Quote> = HashMap::new();

    // Main event loop
    while let Some(quote) = rx.recv().await {
        let key = format!("{}:{}", quote.exchange, quote.symbol);

        // Update latest market state
        latest_quotes.insert(key, quote);

        // Collect all quotes
        let quotes: Vec<Quote> = latest_quotes.values().cloned().collect();

        // Detect arbitrage opportunity
        if let Some(opportunity) = detect_arbitrage(&quotes) {
            println!("\n==============================");

            println!("ARBITRAGE OPPORTUNITY");

            println!(
                "BUY  {} @ {}",
                opportunity.buy_exchange, opportunity.buy_price
            );

            println!(
                "SELL {} @ {}",
                opportunity.sell_exchange, opportunity.sell_price
            );

            println!("NET PROFIT: {}", opportunity.spread);

            println!("==============================\n");
        }
    }

    Ok(())
}
