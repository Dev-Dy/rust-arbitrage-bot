use anyhow::Result;
use futures_util::StreamExt;
use rust_decimal::Decimal;
use serde::Deserialize;
use tokio::sync::mpsc;
use tokio_tungstenite::connect_async;
use tracing::{error, info};

use crate::types::common::Quote;

#[derive(Debug, Deserialize)]
pub struct BinanceBookTicker {
    #[serde(rename = "s")]
    pub symbol: String,

    #[serde(rename = "b")]
    pub bid_price: String,

    #[serde(rename = "a")]
    pub ask_price: String,
}

pub async fn start_binance_stream(tx: mpsc::Sender<Quote>) -> Result<()> {
    let url = "wss://stream.binance.com:9443/ws/btcusdt@bookTicker";

    let (ws_stream, _) = connect_async(url).await?;

    info!("Connected to Binance stream");

    let (_, mut read) = ws_stream.split();

    while let Some(message) = read.next().await {
        match message {
            Ok(msg) => {
                if msg.is_text() {
                    let text = msg.to_text()?;

                    match serde_json::from_str::<BinanceBookTicker>(text) {
                        Ok(data) => {
                            let quote = Quote {
                                exchange: "binance".to_string(),
                                symbol: data.symbol,
                                bid: Decimal::from_str_exact(&data.bid_price)?,
                                ask: Decimal::from_str_exact(&data.ask_price)?,
                                timestamp: current_timestamp(),
                            };
                            // println!("Received quote: {:?}", quote);
                            if let Err(err) = tx.send(quote).await {
                                error!("channel send failed: {:?}", err);
                            };
                        }

                        Err(err) => {
                            error!("parse error: {:?}", err);
                        }
                    }
                }
            }

            Err(err) => {
                error!("ws error: {:?}", err);
            }
        }
    }

    Ok(())
}

fn current_timestamp() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};

    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}
