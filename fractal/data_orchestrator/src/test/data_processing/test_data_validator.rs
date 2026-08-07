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

#[cfg(test)]
mod tests {
    use crate::data_processing::price_validator::PriceValidator;
    use fractal_common::enums::ohlc::OHLC;
    use fractal_common::messages::price::Price;

    fn make_price(val: f64, timestamp: u64) -> Price {
        Price::new(timestamp, val, val, val, val, val, 0)
    }

    fn default_validator() -> PriceValidator {
        PriceValidator::new(true, 10.0, 3.0, true, true,3)
    }

    /// Builds 10 past prices that zigzag between 99 and 101 (newest first).
    /// Returns between consecutive candles alternate between ~-2% and ~+2%, giving
    /// a non-zero MAD (~0.99%) so the MAD-Z outlier check can meaningfully fire.
    fn zigzag_past_prices() -> Vec<Price> {
        let vals: [f64; 10] = [100.0, 101.0, 99.0, 101.0, 99.0, 101.0, 99.0, 101.0, 99.0, 101.0];
        vals.iter().enumerate()
            .map(|(i, &v)| {
                let mut p = Price::new(2000 - i as u64, v, v, v, v, v, 0);
                p.set_is_valid(true);
                p
            })
            .collect()
    }

    #[test]
    fn test_check_for_zero_values_pass() {
        let validator = default_validator();
        let price = make_price(100.0, 123456789);
        assert!(validator.check_for_invalid_values(&price));
    }

    #[test]
    fn test_check_for_zero_values_fail() {
        let validator = default_validator();
        let price = make_price(0.0, 1234567890);
        assert!(!validator.check_for_invalid_values(&price));
    }

    #[test]
    fn test_check_for_zero_values_rejects_negative() {
        let validator = default_validator();
        let price = make_price(-100.0, 1234567890);
        assert!(!validator.check_for_invalid_values(&price));
    }

    #[test]
    fn test_check_for_zero_values_rejects_nan() {
        let validator = default_validator();
        let price = make_price(f64::NAN, 1234567890);
        assert!(!validator.check_for_invalid_values(&price));
    }

    #[test]
    fn test_check_ohlc_geometry_valid() {
        let validator = default_validator();
        // open=100, close=105, high=110, low=95 — all consistent
        let price = Price::new(1234567890, 100.0, 105.0, 110.0, 95.0, 1.0, 0);
        assert!(validator.check_ohlc_geometry(&price));
    }

    #[test]
    fn test_check_ohlc_geometry_high_below_low() {
        let validator = default_validator();
        // high < low — structurally impossible candle
        let price = Price::new(1234567890, 100.0, 100.0, 90.0, 110.0, 1.0, 0);
        assert!(!validator.check_ohlc_geometry(&price));
    }

    #[test]
    fn test_check_ohlc_geometry_close_above_high() {
        let validator = default_validator();
        // close > high — close can't be above the candle's high
        let price = Price::new(1234567890, 100.0, 120.0, 110.0, 95.0, 1.0, 0);
        assert!(!validator.check_ohlc_geometry(&price));
    }

    #[test]
    fn test_check_ohlc_geometry_open_below_low() {
        let validator = default_validator();
        // open < low — open can't be below the candle's low
        let price = Price::new(1234567890, 80.0, 100.0, 110.0, 95.0, 1.0, 0);
        assert!(!validator.check_ohlc_geometry(&price));
    }

    #[test]
    fn test_check_open_continuity_within_tolerance() {
        let validator = default_validator();
        let prev = make_price(100.0, 123);
        let new = make_price(105.0, 124); // new open 5% above prev close — within 10%
        assert!(validator.check_candle_open_close_continuity(&new, prev));
    }

    #[test]
    fn test_check_open_continuity_exceeds_tolerance() {
        let validator = default_validator();
        let prev = make_price(100.0, 123);
        let new = make_price(120.0, 124); // new open 20% above prev close — exceeds 10%
        assert!(!validator.check_candle_open_close_continuity(&new, prev));
    }

    #[test]
    fn test_filter_out_uninitialised_prices() {
        let validator = default_validator();
        let mut valid = make_price(100.0, 123);
        valid.set_is_valid(true);
        let invalid = make_price(0.0, 0);
        let filtered = validator.filter_out_uninitialised_prices(vec![valid.clone(), invalid]);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].get(OHLC::Close), 100.0);
    }

    #[test]
    fn test_check_for_statistical_outliers_accepts_normal() {
        let validator = default_validator();
        // Zigzag gives MAD ~0.99% in return space; 0.5% return is well within threshold
        let past = zigzag_past_prices();
        let normal = make_price(100.5, 3000); // 0.5% return from past[0]=100.0
        assert!(validator.check_for_statistical_outliers(&normal, past));
    }

    #[test]
    fn test_check_for_statistical_outliers_rejects_outlier() {
        let validator = default_validator();
        // Zigzag gives MAD ~0.99% in return space; 20% return is a clear outlier
        let past = zigzag_past_prices();
        let outlier = make_price(120.0, 3000); // 20% return from past[0]=100.0
        assert!(!validator.check_for_statistical_outliers(&outlier, past));
    }

    #[test]
    fn test_validate_passes_all_checks() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            past.push(make_price(100.0 + i as f64, 1000 + i));
        }
        let new = make_price(102.0, 2000);
        assert!(validator.validate(&new, past));
    }

    #[test]
    fn test_validate_fails_zero_check() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            past.push(make_price(100.0 + i as f64, 1000 + i));
        }
        let bad = make_price(0.0, 0);
        assert!(!validator.validate(&bad, past));
    }

    #[test]
    fn test_validate_fails_outlier_check() {
        let validator = default_validator();
        // Zigzag past (MAD ~0.99% in return space); price 108.0 is an 8% return from
        // past[0]=100.0 — within the 10% continuity window but a clear MAD-Z outlier
        let past = zigzag_past_prices();
        let bad = make_price(108.0, 3000);
        assert!(!validator.validate(&bad, past));
    }

    #[test]
    fn test_validate_fails_open_continuity_check() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            let mut price = make_price(100.0 + i as f64, 1000 + i);
            price.set_is_valid(true);
            past.push(price);
        }
        let bad = make_price(120.0, 2000);
        assert!(!validator.validate(&bad, past));
    }
}
