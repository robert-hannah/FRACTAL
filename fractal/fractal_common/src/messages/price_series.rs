// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::messages::price::Price;
use crate::enums::timescale::Timescale;
use crate::enums::ohlc::OHLC;
use crate::utilities::time_utilities;
use crate::SERIES_LENGTH;


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PriceSeries {
    series_length:          usize,
    timescale:              Timescale,
    newest_candle_time_ms:  u64,
    oldest_candle_time_ms:  u64,
    // "prices" is estimated to be about 1KB if SERIS_LENGTH is 32
    // Max for each thread is usually 1MB but can gho up to 8MB
    // Not worrying about stack overflow here
    prices:                 [Price; SERIES_LENGTH],
}

impl Default for PriceSeries {
    fn default() -> Self {
        // Generate an array of SERIES_LENGTH default prices
        let prices: [Price; SERIES_LENGTH] = [Price::default(); SERIES_LENGTH];  
        Self {
            series_length: SERIES_LENGTH,
            timescale: Timescale::M1,
            newest_candle_time_ms: time_utilities::get_current_epoch_time_ms(), 
            oldest_candle_time_ms: time_utilities::get_current_epoch_time_ms(), 
            prices
        }
    }
}

impl PriceSeries {
    pub fn new(timescale: Timescale, prices: [Price; SERIES_LENGTH]) -> Self {
        Self {
            series_length: SERIES_LENGTH,
            timescale,
            newest_candle_time_ms: prices[0].get_timestamp_ms(),
            oldest_candle_time_ms: prices[prices.len() - 1].get_timestamp_ms(),
            prices
        }
    }

    pub fn get_price_type(&self, price_type: OHLC) -> [f32; SERIES_LENGTH] {
        let mut prices = [0.0; SERIES_LENGTH];
        for i in 0..SERIES_LENGTH {
            prices[i] = self.prices[i].get(price_type);
        }
        prices
    }
    pub fn get_series_length(&self) -> usize {
        self.series_length
    }
    pub fn get_prices(&self) -> &[Price; SERIES_LENGTH] {
        &self.prices
    }
    pub fn get_timescale(&self) -> Timescale {
        self.timescale
    }
    pub fn get_newest_candle_time_ms(&self) -> u64 {
        self.newest_candle_time_ms
    }
    pub fn get_oldest_candle_time_ms(&self) -> u64 {
        self.oldest_candle_time_ms
    }
}
