// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum FeatureType {
    SMA                 = 0,    
    EMA                 = 1,
    MACD                = 2,
    RSI                 = 3
}

impl FeatureType {
    pub fn from_string(value: &str) -> Option<FeatureType> {
        match value {
            "SMA" => Some(FeatureType::SMA),
            "EMA" => Some(FeatureType::EMA),
            "MACD" => Some(FeatureType::MACD),
            "RSI" => Some(FeatureType::RSI),
            _ => None
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            FeatureType::SMA => "SMA".to_string(),
            FeatureType::EMA => "EMA".to_string(),
            FeatureType::MACD => "MACD".to_string(),
            FeatureType::RSI => "RSI".to_string()
        }
    }
}
