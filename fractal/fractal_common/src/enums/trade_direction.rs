// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use serde::{Deserialize, Serialize};

// Local


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TradeDirection {
    Hold = 0,
    Long = 1,
    Short = 2
}

impl TradeDirection {
    pub fn to_string(&self, abbreviate: bool) -> String {
        match self {
            TradeDirection::Hold => if abbreviate {"H".to_string()} else {"Hold".to_string()},
            TradeDirection::Long => if abbreviate {"L".to_string()} else {"Long".to_string()},
            TradeDirection::Short => if abbreviate {"S".to_string()} else {"Short".to_string()}
        }
    }
}
