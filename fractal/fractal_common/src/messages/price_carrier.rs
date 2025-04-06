// // -----------------------------------------------------------------------------------------------------------------
// // Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// // Reuse of this software or any components within without prior permission is strictly prohibited.
// // Ⓒ 2025 Robert Hannah - All rights reserved.
// // -----------------------------------------------------------------------------------------------------------------

// // Standard
// use std::fmt;

// // Package
// use chrono::{DateTime, Utc};
// use serde::{Deserialize, Serialize};

// // Local
// use crate::messages::price::Price;
// use crate::messages::timescale::Timescale;

// // Consts
// const NUM_TIMESCALES: usize = 6;
// const PRICES_PER_TIMESCALE: usize = 32;


// #[derive(Serialize, Deserialize, Clone, Debug)]
// pub struct PriceCarrier {
//     // This is a fixed array of tuples. Used over hashmap as hashmap is a heap allocated type
//     all_prices: [(Timescale, [Price; PRICES_PER_TIMESCALE]); NUM_TIMESCALES],
// }

// impl fmt::Display for PriceCarrier {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         for (timescale, prices) in &self.all_prices {

//             // Create a vector of formatted date-time strings
//             let time_strings: Vec<String> = prices.iter().map(|price| {
//                 // Convert the timestamp to a NaiveDateTime
//                 let datetime: DateTime<Utc> = DateTime::from_timestamp(price.timestamp as i64, 0).unwrap();
//                 // Format the datetime as a string
//                 datetime.format("%H:%M").to_string()
//             }).collect();

//             // Write the timescale, length of prices, and formatted entries to the formatter
//             write!(
//                 f,
//                 "\n\nPriceCarrier(Timescale: {:?}, Entries: [{}])\n",
//                 timescale,
//                 time_strings.join(", ")
//             )?;
//         }
//         Ok(())
//     }
// }

// #[allow(dead_code)]
// impl PriceCarrier {

//     // Constructor to create a new PriceCarrier with an empty list of prices
//     pub fn new() -> Self {
//         // This is essentially list comprehension - middle line is the tuple, |var| is the loop variable
//         let all_prices = Timescale::ALL.map(|timescale| {
//             (timescale, [Price::default(); PRICES_PER_TIMESCALE])
//         });

//         PriceCarrier{all_prices}
//     }

//     // Method to get prices for a specific timescale
//     pub fn get_prices_for_timescale(&self, timescale: Timescale) -> [Price; PRICES_PER_TIMESCALE] {
//         self.all_prices[timescale as usize].1
//     }

//     pub fn forward_shift_prices(&mut self, mut new_price: Price, timescale: Timescale) {
//         // Update price with correct timescale
//         new_price.timescale = timescale;
//         // All new prices to the front of the array without changing the length of the array
//         // Find the index of the timescale in the array
//         if let Some((_, prices)) = self.all_prices.iter_mut().find(|(ts, _)| *ts == timescale) {
//             // Shift elements to the right without using pop or push_front as array is fixed size
//             for i in (1..PRICES_PER_TIMESCALE).rev() {
//                 prices[i] = prices[i - 1];
//             }
//             // Insert the new price at the beginning
//             prices[0] = new_price;
//         } else {
//             // Handle case where timescale is not found
//             log::error!("Timescale {:?} not found when doing price forward shift.", timescale);
//         }

//         // Useful debug - however this will only show updates for other timescales on next update
//         // if timescale == Timescale::M1 {
//         //     let prices = self.get_prices_for_timescale(timescale);
//         //     for (i, price) in prices.iter().enumerate() {
//         //         log::debug!("Price history [{}/32]: {:?}", i+1, price);
//         //     }
//         // }
//     }

//     pub fn update_price(&mut self, new_price: Price) {
//         // Based on new price, update latest candle for each timescale
//         for (_, prices) in &mut self.all_prices {
//             let current_price = &mut prices[0];

//             current_price.close = new_price.close;
//             current_price.high = current_price.high.max(new_price.high);
//             current_price.low = current_price.low.min(new_price.low);

//             // Just in case
//             if current_price.open == 0.0 {
//                 current_price.open = new_price.open;
//             }
//         }
//     }
// }
