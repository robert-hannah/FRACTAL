// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TradeDirection {
    Hold = 0,
    Long = 1,
    Short = 2,
}

impl TradeDirection {
    pub fn to_string(&self) -> String {
        match self {
            TradeDirection::Hold => "Hold".to_string(),
            TradeDirection::Long => "Long".to_string(),
            TradeDirection::Short => "Short".to_string(),
        }
    }
}
