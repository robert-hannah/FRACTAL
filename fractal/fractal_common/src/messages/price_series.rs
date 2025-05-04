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
    series_length:      usize,
    timescale:          Timescale,
    start_time:         u64,
    end_time:           u64,
    prices:             [Price; SERIES_LENGTH],
}

impl Default for PriceSeries {
    fn default() -> Self {
        // Generate an array of SERIES_LENGTH default prices
        let prices: [Price; SERIES_LENGTH] = [Price::default(); SERIES_LENGTH];

        Self {
            series_length: SERIES_LENGTH,
            timescale: Timescale::M1,  // Default to M1
            start_time: time_utilities::get_current_epoch_time_ms(), 
            end_time: time_utilities::get_current_epoch_time_ms(), 
            prices
        }
    }
}

impl PriceSeries {
    pub fn random(timescale: Timescale) -> Self {
        // Generate an array of SERIES_LENGTH random prices
        let prices: [Price; SERIES_LENGTH] = (0..SERIES_LENGTH)
            .map(|_| Price::random())
            .collect::<Vec<Price>>()
            .try_into()  // Convert Vec<Price> to [Price; SERIES_LENGTH]
            .expect("Failed to create array of 32 Prices");

        Self {
            series_length: SERIES_LENGTH,
            timescale: timescale.clone(),
            start_time: time_utilities::get_current_epoch_time_ms(), 
            end_time: time_utilities::get_current_epoch_time_ms(), 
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
}


// pub fn forward_shift_prices(&mut self, mut new_price: Price, timescale: Timescale) {
//     // Update price with correct timescale
//     new_price.timescale = timescale;
//     // All new prices to the front of the array without changing the length of the array
//     // Find the index of the timescale in the array
//     if let Some((_, prices)) = self.all_prices.iter_mut().find(|(ts, _)| *ts == timescale) {
//         // Shift elements to the right without using pop or push_front as array is fixed size
//         for i in (1..PRICES_PER_TIMESCALE).rev() {
//             prices[i] = prices[i - 1];
//         }
//         // Insert the new price at the beginning
//         prices[0] = new_price;
//     } else {
//         // Handle case where timescale is not found
//         log::error!("Timescale {:?} not found when doing price forward shift.", timescale);
//     }

//     // Useful debug - however this will only show updates for other timescales on next update
//     // if timescale == Timescale::M1 {
//     //     let prices = self.get_prices_for_timescale(timescale);
//     //     for (i, price) in prices.iter().enumerate() {
//     //         log::debug!("Price history [{}/32]: {:?}", i+1, price);
//     //     }
//     // }
// }

// pub fn update_price(&mut self, new_price: Price) {
//     // Based on new price, update latest candle for each timescale
//     for (_, prices) in &mut self.all_prices {
//         let current_price = &mut prices[0];

//         current_price.close = new_price.close;
//         current_price.high = current_price.high.max(new_price.high);
//         current_price.low = current_price.low.min(new_price.low);

//         // Just in case
//         if current_price.open == 0.0 {
//             current_price.open = new_price.open;
//         }
//     }
// }