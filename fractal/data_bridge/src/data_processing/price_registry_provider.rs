// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::price_series::PriceSeries;
use fractal_common::messages::price::Price;
use fractal_common::enums::timescale::Timescale;
use fractal_common::enums::ticker::Ticker;

// Local
use crate::component::SERIES_LENGTH;
use crate::component::MAX_CANDLE_HISTORY;


/// Responsibilities:
///     - Generate price series registries from price history
#[derive(Clone, Debug)]
pub struct PriceRegistryProvider {
    ticker: Ticker
}

impl PriceRegistryProvider {
    pub fn new(ticker: Ticker) -> Self {
        Self {
            ticker
        }
    }

    /// Generate price series registries from price history
    pub fn generate_price_series_registry(&self, all_prices: HashMap<Timescale, [Price; MAX_CANDLE_HISTORY]>, time_of_validity_ms: u64) -> Option<PriceSeriesRegistry> {
        let mut price_series: HashMap<Timescale, PriceSeries> = HashMap::new();

        for (timescale, prices) in all_prices.iter() {
            if prices.len() != MAX_CANDLE_HISTORY {
                log::error!("Prices made it to PriceRegistryProvider but did not have enough data");
                return None;
            }
            // This creates a slice and then casts into an array
            // Not ideal but because it's an array and on stack it's highly efficient and this is basically the only way
            let price_series_instance = PriceSeries::new(
                *timescale,
                prices[0..SERIES_LENGTH].try_into().unwrap()  
            );
            // Array is now on heap, great
            // May not matter though as data from here onwards is read only?
            price_series.insert(*timescale, price_series_instance);
        }

        Some(PriceSeriesRegistry::new(
            self.ticker.clone(),
            true,
            SERIES_LENGTH,
            time_of_validity_ms,
            price_series,
        ))
    }
}
