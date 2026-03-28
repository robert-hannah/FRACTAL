// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use serde::{Deserialize, Serialize};

// Local


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
            Ticker::XRPUSD => "XRPUSD".to_string()
        }
    }

    pub fn from_string(s: &str) -> Option<Self> {
        match s {
            "BTCUSD" => Some(Ticker::BTCUSD),
            "ETHUSD" => Some(Ticker::ETHUSD),
            "LTCUSD" => Some(Ticker::LTCUSD),
            "XRPUSD" => Some(Ticker::XRPUSD),
            _ => None
        }
    }
}
