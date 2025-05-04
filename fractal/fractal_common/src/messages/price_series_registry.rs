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
use crate::enums::ticker::Ticker;
use crate::enums::timescale::Timescale;
use crate::utilities::time_utilities;
use crate::TIMESCALES_INVOLVED;


#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PriceSeriesRegistry {
    ticker:                 Ticker,
    is_valid:               bool,           // Are all series complete
    series_length:          usize,          // Length of a PriceSeries (all should be the same)
    time_of_validity_ms:    u64,            // Time of creation
    data:                   [PriceSeries; TIMESCALES_INVOLVED]
}

impl Default for PriceSeriesRegistry {
    fn default() -> Self {
        // Generate an array of PriceSeries
        let data: [PriceSeries; TIMESCALES_INVOLVED] = array::from_fn(|_| {
            PriceSeries::default()
        });
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            series_length: data[0].get_series_length(),
            time_of_validity_ms: time_utilities::get_current_epoch_time_ms(),
            data
        }
    }
}

impl PriceSeriesRegistry {
    pub fn random() -> Self {
        // Generate an array of PriceSeries
        let data: [PriceSeries; TIMESCALES_INVOLVED] = array::from_fn(|index| {
            let timescale = Timescale::from_int(index).expect("Invalid Timescale index");
            PriceSeries::random(timescale)
        });
        Self {
            ticker: Ticker::BTCUSD,
            is_valid: false,
            series_length: data[0].get_series_length(),
            time_of_validity_ms: time_utilities::get_current_epoch_time_ms(),
            data
        }
    }

    pub fn get_price_series(&self, timescale: Timescale) -> &PriceSeries {
        &self.data[timescale as usize]
    }
    pub fn get_time_of_validity_ms(&self) -> u64 {
        self.time_of_validity_ms
    }
    pub fn get_ticker(&self) -> Ticker {
        self.ticker
    }
}
