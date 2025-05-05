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
    all_price_data: [[Price; MAX_CANDLE_HISTORY]; Timescale::SIZE],
    current_candle_times: [u64; Timescale::SIZE]
}

impl PriceHistory {
    pub fn new() -> Self {
        Self {
            all_price_data: [[Price::default(); MAX_CANDLE_HISTORY]; Timescale::SIZE],
            current_candle_times: [0; Timescale::SIZE]
        }
    }

    pub fn handle_price_update(&mut self, price: Price) {
        // Create list of current candle times (respecitve to time divisor) for RawPrice update  
        let new_candle_times: [u64; Timescale::SIZE] = Timescale::ALL.map(|timescale| {
            // Truncates price time to nearest candle -> since int, automatically does floor division
            let factor = timescale.as_secs() as u64;
            (price.get_timestamp_ms() / factor) * factor
        });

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
