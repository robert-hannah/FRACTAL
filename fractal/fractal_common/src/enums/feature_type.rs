// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FeatureType {
    SMA = 0,
    EMA = 1,
    MACD = 2,
    RSI = 3,
    ATR = 4,
}

impl FeatureType {
    pub fn from_string(value: &str) -> Option<FeatureType> {
        match value {
            "SMA" => Some(FeatureType::SMA),
            "EMA" => Some(FeatureType::EMA),
            "MACD" => Some(FeatureType::MACD),
            "RSI" => Some(FeatureType::RSI),
            "ATR" => Some(FeatureType::ATR),
            _ => None,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            FeatureType::SMA => "SMA".to_string(),
            FeatureType::EMA => "EMA".to_string(),
            FeatureType::MACD => "MACD".to_string(),
            FeatureType::RSI => "RSI".to_string(),
            FeatureType::ATR => "ATR".to_string(),
        }
    }
}
