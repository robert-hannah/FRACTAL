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
use std::cmp::Ordering;

// Package
use fractal_common::enums::ohlc::OHLC;
use fractal_common::messages::price::Price;

// Local


/// Responsibilities:
///     - Validate incoming message schema (e.g. price and timestamp are present and correct).
///     - Filter out outliers using statistical thresholds (e.g. z-score or relative % change).
#[derive(Clone, Debug)]
pub struct PriceValidator {
    candle_continuity_enabled: bool,
    candle_continuity_tolerance_percentage: f64,
    modified_z_score_threshold: f64,
    outlier_detection_enabled: bool,
    candle_geometry_check_enabled: bool,
    min_history_size: usize,
}

impl PriceValidator {
    pub fn new(
        candle_continuity_enabled: bool,
        candle_continuity_tolerance_percentage: f64,
        modified_z_score_threshold: f64,
        outlier_detection_enabled: bool,
        candle_geometry_check_enabled: bool,
        min_history_size: usize,
    ) -> Self {
        PriceValidator {
            candle_continuity_enabled,
            candle_continuity_tolerance_percentage,
            modified_z_score_threshold,
            outlier_detection_enabled,
            candle_geometry_check_enabled,
            min_history_size,
        }
    }

    /// Validate incoming message (e.g. price and timestamp are present and correct).
    pub fn validate(&self, price: &Price, past_prices: Vec<Price>) -> bool {
        // Check for zero, negative, or non-finite values
        if !self.check_for_invalid_values(price) {
            log::warn!("Price validation failed: Zero, negative, or non-finite value in most recent price update.");
            return false;
        }

        // Check OHLC geometric relationship (high >= open/close >= low, high >= low)
        if self.candle_geometry_check_enabled && !self.check_ohlc_geometry(price) {
            log::warn!("Price validation failed: OHLC geometry violated (high/low inconsistent with open/close).");
            return false;
        }

        // Filter prices which haven't been populated yet
        let filtered_past_prices = self.filter_out_uninitialised_prices(past_prices);

        // Require a minimum number of prices to make a valid judgment
        if filtered_past_prices.len() >= self.min_history_size {
            // Check for statistical outliers using MAD-Z on percentage returns
            if !self.check_for_statistical_outliers(price, filtered_past_prices.clone()) {
                log::warn!(
                    "Price validation failed: Based on recent prices, the current price was \
                    detected as a statistical outlier and rejected.");
                return false;
            }

            // Check that new candle opens within tolerance of the previous candle's close
            if self.candle_continuity_enabled
                && !self.check_candle_open_close_continuity(price, filtered_past_prices[0])
            {
                log::warn!(
                    "Price validation failed: New candle open is outside tolerance of previous candle close."
                );
                return false;
            }
        }

        // Price is valid!
        true
    }

    /// Uses a modified Z-score based on the median and median absolute deviation (MAD) of
    /// candle-to-candle percentage returns.
    ///
    /// Percentage returns are used rather than absolute prices to make the check
    /// scale-invariant: at $100 BTC a $5 move is 5%; at $100,000 BTC it is 0.005%.
    /// Computing MAD on absolute prices collapses the MAD to near-zero during tight
    /// consolidation at any price level, causing the threshold to fire on perfectly
    /// normal moves. Returns keep the scale constant regardless of asset price.
    ///
    /// The modified Z-score formula: `0.6745 × |new_return − median_return| / MAD`
    /// Threshold 3.5 means the new candle's return is 3.5× the typical deviation from
    /// the median return — the Iglewicz & Hoaglin standard, now applied in return space.
    ///
    /// `past_prices[0]` must be the most recent past candle (newest-first ordering).
    pub fn check_for_statistical_outliers(&self, price: &Price, past_prices: Vec<Price>) -> bool {
        // Skip outlier detection if disabled in config — needs calibration before enabling in production
        if !self.outlier_detection_enabled {
            log::warn!("Statistical outlier validation check disabled.");
            return true;
        }

        let mut results: Vec<bool> = Vec::new();

        for ohlc in OHLC::ALL.iter() {
            if ohlc == &OHLC::Volume {
                continue; // Skip volume for outlier detection
            }

            // Compute candle-to-candle percentage returns for the historical window.
            // past_prices[0] is the most recent; windows step newer → older.
            // Return = (newer - older) / older
            let returns: Vec<f64> = past_prices.windows(2)
                .filter_map(|w| {
                    let older = w[1].get(ohlc.clone());
                    if older == 0.0 { None } else { Some((w[0].get(ohlc.clone()) - older) / older) }
                })
                .collect();

            if returns.is_empty() {
                results.push(true);
                continue;
            }

            // The new candle's return relative to the most recent past candle
            let most_recent = past_prices[0].get(ohlc.clone());
            if most_recent == 0.0 {
                results.push(true);
                continue;
            }
            let new_return = (price.get(ohlc.clone()) - most_recent) / most_recent;

            // Median of historical returns
            let mut sorted = returns.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
            let median = if sorted.len() % 2 == 0 {
                (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
            } else {
                sorted[sorted.len() / 2]
            };

            // Median Absolute Deviation of historical returns
            let deviations: Vec<f64> = returns.iter().map(|v| (*v - median).abs()).collect();
            let mad = {
                let mut dev_sorted = deviations.clone();
                dev_sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                if dev_sorted.len() % 2 == 0 {
                    (dev_sorted[dev_sorted.len() / 2 - 1] + dev_sorted[dev_sorted.len() / 2]) / 2.0
                } else {
                    dev_sorted[dev_sorted.len() / 2]
                }
            };

            // MAD of zero means all historical returns are identical — no basis to detect outliers
            if mad == 0.0 {
                results.push(true);
                continue;
            }

            let modified_z = 0.6745 * (new_return - median).abs() / mad;

            log::trace!(
                "MAD-Z {:?}: new_return={:+.4}% median={:+.4}% mad={:.4}% z={:.3} / {:.1} ({:.1}% of threshold)",
                ohlc,
                new_return * 100.0,
                median * 100.0,
                mad * 100.0,
                modified_z,
                self.modified_z_score_threshold,
                (modified_z / self.modified_z_score_threshold) * 100.0,
            );

            if modified_z > self.modified_z_score_threshold {
                log::warn!(
                    "MAD-Z for {:?} return = {:.5} exceeds threshold {}, rejecting update",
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

    /// Checks that the new candle's opening price is within `candle_continuity_tolerance_percentage`% of the
    /// previous candle's closing price.
    ///
    /// Close-to-Open is the most meaningful single-step continuity check: the Open is the
    /// first tick of the new candle and should be near where the market last traded. A large
    /// gap here signals a data feed error or corrupt price. High, Low, and Close are
    /// intra-candle movements from that opening point and are better assessed by the MAD-Z
    /// outlier check when enabled.
    pub fn check_candle_open_close_continuity(&self, price: &Price, previous_price: Price) -> bool {
        let upper = 1.0 + (self.candle_continuity_tolerance_percentage / 100.0);
        let lower = 1.0 - (self.candle_continuity_tolerance_percentage / 100.0);
        let prev_close = previous_price.get(OHLC::Close);
        let new_open = price.get(OHLC::Open);
        let gap_pct = (new_open - prev_close) / prev_close * 100.0;
        log::trace!(
            "Candle continuity: prev_close={:.2} new_open={:.2} gap={:+.3}% tolerance=±{:.1}% ({:.1}% of tolerance)",
            prev_close,
            new_open,
            gap_pct,
            self.candle_continuity_tolerance_percentage,
            (gap_pct.abs() / self.candle_continuity_tolerance_percentage) * 100.0,
        );
        prev_close * lower <= new_open && new_open <= prev_close * upper
    }

    /// Rejects zero, negative, NaN, and infinite price values.
    ///
    /// `!= 0.0` alone would pass NaN (NaN != 0.0 is true) and negative prices.
    /// Using `> 0.0` catches zero and negatives; `.is_finite()` rejects NaN and infinity.
    pub fn check_for_invalid_values(&self, price: &Price) -> bool {
        price.get_timestamp_ms() != 0
            && price.get(OHLC::Open) > 0.0 && price.get(OHLC::Open).is_finite()
            && price.get(OHLC::Close) > 0.0 && price.get(OHLC::Close).is_finite()
            && price.get(OHLC::High) > 0.0 && price.get(OHLC::High).is_finite()
            && price.get(OHLC::Low) > 0.0 && price.get(OHLC::Low).is_finite()
    }

    /// Verifies that the OHLC fields are geometrically consistent:
    ///   high >= open, high >= close, low <= open, low <= close, high >= low.
    ///
    /// A candle where high < low or where open/close fall outside the high–low band is
    /// malformed data that will silently corrupt any downstream indicator using High or Low.
    pub fn check_ohlc_geometry(&self, price: &Price) -> bool {
        let open  = price.get(OHLC::Open);
        let close = price.get(OHLC::Close);
        let high  = price.get(OHLC::High);
        let low   = price.get(OHLC::Low);
        let wick_span = high - low;
        log::trace!(
            "OHLC geometry: open={:.2} close={:.2} high={:.2} low={:.2} wick_span={:.2} body={:+.2}",
            open, close, high, low, wick_span, close - open,
        );
        high >= open && high >= close && low <= open && low <= close && high >= low
    }

    pub fn filter_out_uninitialised_prices(&self, past_prices: Vec<Price>) -> Vec<Price> {
        let filtered_prices: Vec<Price> = past_prices
            .into_iter()
            .filter(|price| price.is_valid())
            .collect();
        filtered_prices
    }
}
