// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use rand::Rng;
use serde::{Deserialize, Serialize};

// Local
use crate::enums::ohlc::OHLC;
use crate::enums::timescale::Timescale;
use crate::utilities::time_utilities;

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct Price {
    timestamp_ms: u64,
    open: f32,
    close: f32,
    high: f32,
    low: f32,
    volume: f32,
    trades: u32,
    is_valid: bool,
}

impl Default for Price {
    fn default() -> Self {
        Self {
            timestamp_ms: time_utilities::get_current_epoch_time_ms(),
            open: 0.0,
            close: 0.0,
            high: 0.0,
            low: 0.0,
            volume: 0.0,
            trades: 0,
            is_valid: false,
        }
    }
}

impl Price {
    pub fn random() -> Self {
        let mut rng = rand::rng();
        Self {
            timestamp_ms: time_utilities::get_current_epoch_time_ms(),
            open: rng.random_range(1_000_f32..10_000_f32),
            close: rng.random_range(1_000_f32..10_000_f32),
            high: rng.random_range(1_000_f32..10_000_f32),
            low: rng.random_range(1_000_f32..10_000_f32),
            volume: rng.random_range(1_000_f32..10_000_f32),
            trades: rng.random_range(1..100),
            is_valid: false,
        }
    }

    pub fn new(
        timestamp_ms: u64,
        open: f32,
        close: f32,
        high: f32,
        low: f32,
        volume: f32,
        trades: u32,
    ) -> Self {
        Self {
            timestamp_ms,
            open,
            close,
            high,
            low,
            volume,
            trades,
            is_valid: false,
        }
    }

    pub fn get(&self, price_type: OHLC) -> f32 {
        match price_type {
            OHLC::Open => self.open,
            OHLC::Close => self.close,
            OHLC::High => self.high,
            OHLC::Low => self.low,
            OHLC::Volume => self.volume
        }
    }

    pub fn set(&mut self, price_type: OHLC, value: f32) {
        match price_type {
            OHLC::Open => { self.open = value },
            OHLC::Close => { self.close = value },
            OHLC::High => { self.high = value },
            OHLC::Low => { self.low = value },
            OHLC::Volume => { self.volume = value }
        }
    }

    pub fn is_valid(&self) -> bool {
        self.is_valid
    }

    pub fn set_is_valid(&mut self, is_valid: bool) {
        self.is_valid = is_valid;
    }

    pub fn get_timestamp_ms(&self) -> u64 {
        self.timestamp_ms
    }

    /// Overwrite timestamp so candle is exactly on the timescale
    /// Truncates price time to nearest candle -> since int, automatically does floor division
    pub fn round_down_timestamp(&mut self, timescale: Timescale) {
        let factor_ms = timescale.as_secs() as u64 * 1000;
        self.timestamp_ms = (self.timestamp_ms / factor_ms) * factor_ms;
    }

    // pub fn populate_from_kraken_websocket(record: &serde_json::Value) -> Result<Price, String> {
    //     let raw_time = record.get("interval_begin")
    //         .and_then(|v| v.as_str())
    //         .and_then(|ts| time_utilities::convert_kraken_time_to_epoch_seconds(ts))
    //         .ok_or("Missing or invalid 'interval_begin'")?;

    //     let raw_timecale = record.get("interval")
    //         .and_then(|v| v.as_u64())
    //         .and_then(|ts| Timescale::from_interval(ts as u16))
    //         .ok_or("Missing or invalid 'interval'")?;

    //     let raw_open = record.get("open")
    //         .and_then(|v| v.as_f64())
    //         .ok_or("Missing or invalid 'open' price")?;

    //     let raw_close = record.get("close")
    //         .and_then(|v| v.as_f64())
    //         .ok_or("Missing or invalid 'close' price")?;

    //     let raw_high = record.get("high")
    //         .and_then(|v| v.as_f64())
    //         .ok_or("Missing or invalid 'high' price")?;

    //     let raw_low = record.get("low")
    //         .and_then(|v| v.as_f64())
    //         .ok_or("Missing or invalid 'low' price")?;

    //     let raw_volume = record.get("volume")
    //         .and_then(|v| v.as_f64())
    //         .ok_or("Missing or invalid 'volume'")?;

    //     Ok(Price {
    //         timestamp: raw_time,
    //         timescale: raw_timecale,
    //         open: raw_open as f32,
    //         close: raw_close as f32,
    //         high: raw_high as f32,
    //         low: raw_low as f32,
    //         volume: raw_volume as f32,
    //         trades: 0,
    //         is_valid: false, // <-- Add this line
    //     })
    // }
}
