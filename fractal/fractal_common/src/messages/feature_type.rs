// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FeatureType {
    MACD  = 0,
    RSI   = 1,
    SMA   = 2,
    EMA   = 3,
    ATR   = 4
}

impl FeatureType {
    pub const COUNT: usize = 5;
}
