// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum OHLC {
    Open        = 0,    
    High        = 1,
    Low         = 2,
    Close       = 3,
    Volume      = 4
}

impl OHLC {
    pub const SIZE: usize = 5;

    pub const ALL: [OHLC; 5] = [
        OHLC::Open,
        OHLC::High,
        OHLC::Low,
        OHLC::Close,
        OHLC::Volume
    ];

    pub fn to_index(&self) -> usize {
        *self as usize
    }

    pub fn to_string(&self) -> String {
        match self {
            OHLC::Open => "Open".to_string(),
            OHLC::High => "High".to_string(),
            OHLC::Low => "Low".to_string(),
            OHLC::Close => "Close".to_string(),
            OHLC::Volume => "Volume".to_string()
        }
    }
}
