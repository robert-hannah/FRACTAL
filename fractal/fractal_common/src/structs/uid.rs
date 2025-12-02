// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Display;

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::enums::ticker::Ticker;
use crate::enums::trade_direction::TradeDirection;


#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct UID {
    identifier: String,
    count_value: u32,
    ticker: Ticker,
    trade_direction: TradeDirection
}

impl Display for UID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl UID {
    pub fn new(ticker: Ticker, trade_direction: TradeDirection, count_value: u32) -> Self {
        let identifier = format!(
            "{}-{}-{}", 
            ticker.to_string(), 
            trade_direction.to_string(true), 
            count_value
        );
        Self {
            identifier,
            count_value,
            ticker,
            trade_direction
        }
    }
}
