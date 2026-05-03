// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::enums::ohlc::OHLC;
use fractal_common::messages::price::Price;

// Local


/// Responsibilities:
///     - Validate incoming message schema (e.g. price and timestamp are present and correct).
///     - Filter out outliers using statistical thresholds (e.g. z-score or relative % change).
#[derive(Clone, Debug)]
pub struct PriceValidator {
    percentage_tolerance: f32,
    modified_z_score_threshold: f32,
    min_history_size: usize
}

impl PriceValidator {
    pub fn new(
        percentage_tolerance: f32,
        modified_z_score_threshold: f32,
        min_history_size: usize
    ) -> Self {
        PriceValidator {
            percentage_tolerance,
            modified_z_score_threshold,
            min_history_size
        }
    }

    /// Validate incoming message (e.g. price and timestamp are present and correct).
    pub fn validate(&self, price: &Price, past_prices: Vec<Price>) -> bool {
        // Check for zero values
        if !self.check_for_zero_values(price) {
            log::warn!("Price validation failed: Zero values found in most recent price update.");
            return false;
        }

        // Filter prices which haven't been populated yet
        let filtered_past_prices = self.filter_out_uninitialised_prices(past_prices);

        // Require a minimum number of prices to make a valid judgment
        if filtered_past_prices.len() > self.min_history_size {
            // Check for statistical outliers
            if !self.check_for_statistical_outliers(price, filtered_past_prices.clone()) {
                log::warn!(
                    "Price validation failed: Based on recent prices, the current price was\
                    detected as a statistical outlier and rejected.");
                return false;
            }

            // Check for percentage change
            if !self.check_for_percentage_change(price, filtered_past_prices[0]) {
                log::warn!(
                    "Price validation failed: Percentage change from previous price to current \
                    price exceeds tolerance."
                );
                return false;
            }
        }

        // Price is valid!
        true
    }

    /// Uses a modified z-score based on the median and median absolute deviation (MAD) to help 
    /// account for the volatility of crypto prices.
    /// This is a more robust method than the standard z-score, which outliers can heavily influence.
    pub fn check_for_statistical_outliers(&self, price: &Price, past_prices: Vec<Price>) -> bool {
        // TODO: Temporary measure until this can be calibrated
        // If the threshold is set to 666, skip outlier detection
        if self.modified_z_score_threshold == 666f32 {
            log::warn!("Statistical outlier validation check disabled.");
            return true;
        }

        let mut results: Vec<bool> = Vec::new();

        for ohlc in OHLC::ALL.iter() {
            if ohlc == &OHLC::Volume {
                continue; // Skip volume for outlier detection
            }

            // Extract values for the given OHLC field
            let values: Vec<f32> = past_prices.iter().map(|p| p.get(ohlc.clone())).collect();

            // Compute the median
            let mut sorted = values.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let median = if sorted.len() % 2 == 0 {
                (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
            } else {
                sorted[sorted.len() / 2]
            };

            // Compute Median Absolute Deviation
            let deviations: Vec<f32> = values.iter().map(|v| (*v - median).abs()).collect();
            let mad = {
                let mut dev_sorted = deviations.clone();
                dev_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
                if dev_sorted.len() % 2 == 0 {
                    (dev_sorted[dev_sorted.len() / 2 - 1] + dev_sorted[dev_sorted.len() / 2]) / 2.0
                } else {
                    dev_sorted[dev_sorted.len() / 2]
                }
            };

            if mad == 0.0 {
                results.push(true);
                continue;
            }

            // Compute modified z-score (based on MAD)
            let modified_z = 0.6745 * (price.get(ohlc.clone()) - median).abs() / mad;

            if modified_z > self.modified_z_score_threshold {
                log::warn!(
                    "MAD-Z for {:?} = {} exceeds threshold {}, rejecting update",
                    ohlc,
                    modified_z,
                    self.modified_z_score_threshold
                );
                results.push(false);
                break;
            }

            results.push(true);
        }
        // Check if all results are true
        results.iter().all(|&result| result)
    }

    pub fn check_for_percentage_change(&self, price: &Price, previous_price: Price) -> bool {
        let upper = 1.0 + (self.percentage_tolerance / 100.0);
        let lower = 1.0 - (self.percentage_tolerance / 100.0);
        previous_price.get(OHLC::Open) * lower <= price.get(OHLC::Open)
            && price.get(OHLC::Open) <= previous_price.get(OHLC::Open) * upper
            && previous_price.get(OHLC::High) * lower <= price.get(OHLC::High)
            && price.get(OHLC::High) <= previous_price.get(OHLC::High) * upper
            && previous_price.get(OHLC::Low) * lower <= price.get(OHLC::Low)
            && price.get(OHLC::Low) <= previous_price.get(OHLC::Low) * upper
            && previous_price.get(OHLC::Close) * lower <= price.get(OHLC::Close)
            && price.get(OHLC::Close) <= previous_price.get(OHLC::Close) * upper
    }

    pub fn check_for_zero_values(&self, price: &Price) -> bool {
        price.get_timestamp_ms() != 0
            && price.get(OHLC::Open) != 0.0
            && price.get(OHLC::Close) != 0.0
            && price.get(OHLC::High) != 0.0
            && price.get(OHLC::Low) != 0.0
    }

    pub fn filter_out_uninitialised_prices(&self, past_prices: Vec<Price>) -> Vec<Price> {
        let filtered_prices: Vec<Price> = past_prices
            .into_iter()
            .filter(|price| price.is_valid())
            .collect();
        filtered_prices
    }
}
