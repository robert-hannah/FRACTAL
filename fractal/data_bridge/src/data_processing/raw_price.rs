// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use fractal_common::enums::ohlc::OHLC;
use serde::{Serialize, Deserialize};


#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct RawPrice {
    timestamp:  u64,   // ms since epoch
    open:       f32,
    close:      f32,
    high:       f32,
    low:        f32,
    volume:     f32,
    trades:     u32
}

impl Default for RawPrice {
    fn default() -> Self {
        Self {
            timestamp:  0, 
            open:       0.0, 
            close:      0.0, 
            high:       0.0, 
            low:        0.0, 
            volume:     0.0,
            trades:     0
        }
    }
}

impl RawPrice {
    pub fn new(timestamp: u64, open: f32, close: f32, high: f32, low: f32, volume: f32, trades: u32) -> Self {
        Self {
            timestamp,
            open,
            close,
            high,
            low,
            volume,
            trades
        }
    }

    pub fn get(&self, price_type: OHLC) -> f32 {
        match price_type {
            OHLC::Timestamp => self.timestamp as f32,
            OHLC::Open => self.open,
            OHLC::Close => self.close,
            OHLC::High => self.high,
            OHLC::Low => self.low,
            OHLC::Volume => self.volume
        }
    }
}
