use std::collections::HashMap;

use crate::types::common::Quote;

#[derive(Default)]
pub struct MarketState {
    pub quotes: HashMap<String, Quote>,
}