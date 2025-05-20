// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::enums::ticker::Ticker;
use crate::enums::timescale::Timescale;
use crate::messages::price_series::PriceSeries;
use crate::utilities::time_utilities;
use crate::SERIES_LENGTH;


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PriceSeriesRegistry {
    ticker:                 Ticker,
    is_valid:               bool,           // Are all series complete
    series_length:          usize,          // Length of a PriceSeries (all should be the same)
    time_of_validity_ms:    u64,            // Time of creation
    data:                   HashMap<Timescale, PriceSeries>
}

impl Default for PriceSeriesRegistry {
    fn default() -> Self {
        let data: HashMap<Timescale, PriceSeries> = Timescale::ALL
            .map(|ts| (ts, PriceSeries::default())).into();

        Self {
            ticker: Ticker::XRPUSD,
            is_valid: false,
            series_length: SERIES_LENGTH,
            time_of_validity_ms: time_utilities::get_current_epoch_time_ms(),
            data,
        }
    }
}

impl PriceSeriesRegistry {
    pub fn new(ticker: Ticker, is_valid: bool, series_length: usize, time_of_validity_ms: u64, data: HashMap<Timescale, PriceSeries>) -> Self {
        Self {
            ticker,
            is_valid,
            series_length,
            time_of_validity_ms,
            data
        }
    }

    pub fn get_price_series(&self, timescale: Timescale) -> PriceSeries {
        self.data.get(&timescale).unwrap().clone()
    }
    pub fn get_time_of_validity_ms(&self) -> u64 {
        self.time_of_validity_ms
    }
    pub fn get_ticker(&self) -> Ticker {
        self.ticker
    }
    pub fn get_series_length(&self) -> usize{
        self.series_length
    }
}
