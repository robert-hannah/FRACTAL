// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;
use fractal_common::messages::price_series::PriceSeries;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::component::SERIES_LENGTH;

/// Responsibilities:
///     - Generate price series registries from price history
#[derive(Clone, Debug)]
pub struct PriceRegistryProvider {
    ticker: Ticker,
}

impl PriceRegistryProvider {
    pub fn new(ticker: Ticker) -> Self {
        Self { ticker }
    }

    /// Generate price series registries from price history
    pub fn generate_price_series_registry(
        &self,
        all_prices: &HashMap<Timescale, [Price; MAX_CANDLE_HISTORY]>,
        time_of_validity_ms: u64
    ) -> Option<PriceSeriesRegistry> {
        let mut price_series: HashMap<Timescale, PriceSeries> = HashMap::new();

        for (timescale, prices) in all_prices.iter() {
            if prices.len() != MAX_CANDLE_HISTORY {
                log::error!("Prices made it to PriceRegistryProvider but did not have enough data");
                return None;
            }
            // This creates a slice and then casts into an array
            // Not ideal but because it's an array and on stack it's highly efficient and this is basically the only way
            let price_series_instance =
                PriceSeries::new(*timescale, prices[0..SERIES_LENGTH].try_into().unwrap());
            // Array is now on heap, great
            // May not matter though as data from here onwards is read only?
            price_series.insert(*timescale, price_series_instance);
        }

        Some(PriceSeriesRegistry::new(
            self.ticker.clone(),
            true,
            SERIES_LENGTH,
            time_of_validity_ms,
            price_series
        ))
    }
}
