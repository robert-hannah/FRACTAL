// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Ticker {
    BTCUSD = 0,
    ETHUSD = 1,
    LTCUSD = 2,
    XRPUSD = 3
}

impl Ticker {
    pub fn to_string(&self) -> String {
        match self {
            Ticker::BTCUSD => "BTCUSD".to_string(),
            Ticker::ETHUSD => "ETHUSD".to_string(),
            Ticker::LTCUSD => "LTCUSD".to_string(),
            Ticker::XRPUSD => "XRPUSD".to_string(),
        }
    }
}
