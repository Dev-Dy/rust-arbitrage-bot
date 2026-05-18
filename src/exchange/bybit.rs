use anyhow::Result;

use futures_util::{SinkExt, StreamExt};

use rust_decimal::Decimal;

use serde_json::Value;

use tokio::sync::mpsc;

use tokio_tungstenite::connect_async;

use tracing::{error, info};

use crate::types::common::Quote;

pub async fn start_bybit_stream(tx: mpsc::Sender<Quote>) -> Result<()> {
    let url = "wss://stream.bybit.com/v5/public/spot";

    let (ws_stream, _) = connect_async(url).await?;

    info!("Connected to Bybit stream");

    let (mut write, mut read) = ws_stream.split();

    // Subscribe to BTCUSDT ticker
    let subscribe_message = r#"{
        "op": "subscribe",
        "args": ["tickers.BTCUSDT"]
    }"#;

    write.send(subscribe_message.into()).await?;

    while let Some(message) = read.next().await {
        match message {
            Ok(msg) => {
                if msg.is_text() {
                    let text = msg.to_text()?;

                    let value: Value = serde_json::from_str(text)?;

                    // Ignore messages without "data"
                    if let Some(data) = value.get("data") {
                        let bid = data.get("bid1Price").and_then(|v| v.as_str());

                        let ask = data.get("ask1Price").and_then(|v| v.as_str());

                        if let (Some(bid), Some(ask)) = (bid, ask) {
                            let quote = Quote {
                                exchange: "bybit".to_string(),

                                symbol: "BTCUSDT".to_string(),

                                bid: Decimal::from_str_exact(bid)?,

                                ask: Decimal::from_str_exact(ask)?,

                                timestamp: current_timestamp(),
                            };

                            println!("BYBIT QUOTE: {:?}", quote);

                            if let Err(err) = tx.send(quote).await {
                                error!("channel send error: {:?}", err);
                            }
                        }
                    }
                }
            }

            Err(err) => {
                error!("Bybit websocket error: {:?}", err);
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
