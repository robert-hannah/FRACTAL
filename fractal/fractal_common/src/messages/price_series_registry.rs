// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::array;

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::messages::price_series::PriceSeries;
use crate::messages::ticker::Ticker;
use crate::messages::timescale::Timescale;
use crate::utilities::time_utilities;

// Consts
const MAX_PRICE_SERIES: usize = Timescale::COUNT;


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PriceSeriesRegistry {
    pub ticker:                 Ticker,
    pub is_valid:               bool,           // Are all series complete
    pub series_length:          usize,          // Length of a PriceSeries (all should be the same)
    pub time_of_validity_ms:    u64,            // Time of creation
    pub data:                   [PriceSeries; MAX_PRICE_SERIES]
}

impl Default for PriceSeriesRegistry {
    fn default() -> Self {
        // Generate an array of PriceSeries
        let data: [PriceSeries; MAX_PRICE_SERIES] = array::from_fn(|_| {
            PriceSeries::default()
        });
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            series_length: data[0].series_length,
            time_of_validity_ms: time_utilities::get_current_epoch_time_ms(),
            data
        }
    }
}

impl PriceSeriesRegistry {
    pub fn random() -> Self {
        // Generate an array of PriceSeries
        let data: [PriceSeries; MAX_PRICE_SERIES] = array::from_fn(|index| {
            let timescale = Timescale::from_int(index).expect("Invalid Timescale index");
            PriceSeries::random(timescale)
        });
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            series_length: data[0].series_length,
            time_of_validity_ms: time_utilities::get_current_epoch_time_ms(),
            data
        }
    }

    pub fn get_price_series(&self, timescale: Timescale) -> &PriceSeries {
        &self.data[timescale as usize]
    }
}
