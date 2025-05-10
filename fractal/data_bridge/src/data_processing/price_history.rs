// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;
// use fractal_common::enums::ohlc::OHLC;

// Local
use crate::MAX_CANDLE_HISTORY;


pub struct PriceHistory {
    timescale: Timescale,
    all_price_data: [Price; MAX_CANDLE_HISTORY],
    current_candle_time: u64,
    valid_full_history: bool,            // This will be false if history is not full or if there's a faulty candle
    invalid_candle_indexes: Vec<usize>
}

impl PriceHistory {
    pub fn new(timescale: Timescale) -> Self {
        Self {
            timescale,
            all_price_data: [Price::default(); MAX_CANDLE_HISTORY],
            current_candle_time: 0,
            valid_full_history: false,
            invalid_candle_indexes: Vec::<usize>::new()
        }
    }

    pub fn get_last_prices(&self, count: usize) -> &[Price] {
        log::trace!("Fetching last {} prices for timescale: {} for data cleaning", count, self.timescale.to_string());
        &self.all_price_data[0..count]
    }

    pub fn handle_price_update(&mut self, price: Price) {
        // Find candle timestamp from Price update 
        let new_price_candle_time: u64 = {
            // Truncates price time to nearest candle -> since int, automatically does floor division
            let factor = self.timescale.as_secs() as u64;
            (price.get_timestamp_ms() / factor) * factor
        };

        // TODO: THIS IS ALL CODE FROM ACT2... REFACTOR REQUIRED
        // Update prices / create new candles
        // for i in 0..NUM_TIMESCALES {
        //     // If rounded timestamp does not equal current minute, it's a new timestamp! 
        //     if self.current_candle_times[i] != price_candle_times[i] {
        //         self.current_candle_times[i] = price_candle_times[i];
        //         // Overwrite timestep to be exact on the timescale
        //         price.timestamp = price_candle_times[i];
        //         // Forward shift prices
        //         if let Some(timescale) = Timescale::from_int(i) {
        //             self.price_carrier.forward_shift_prices(price.clone(), timescale);
        //         } else {
        //             panic!("{} is not a valid Timescale index!", i);
        //         }
        //     } else if i == 0 {
        //         // If M1 timescale isn't changing candle, all current candles should be updated and loop broken
        //         self.price_carrier.update_price(price);
        //         break;
        //     } else {
        //         // So a not updated M30 doesn't also check H1 and H4 updates
        //         break;
        //     }
        // }
        // self.price_carrier.clone()
    }
}
