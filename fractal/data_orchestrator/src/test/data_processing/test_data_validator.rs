// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use crate::data_processing::price_validator::PriceValidator;
    use fractal_common::enums::ohlc::OHLC;
    use fractal_common::messages::price::Price;

    fn make_price(val: f32, timestamp: u64) -> Price {
        Price::new(timestamp, val, val, val, val, val, 0)
    }

    fn default_validator() -> PriceValidator {
        PriceValidator::new(10.0, 3.0, 3)
    }

    #[test]
    fn test_check_for_zero_values_pass() {
        let validator = default_validator();
        let price = make_price(100.0, 123456789);
        assert!(validator.check_for_zero_values(&price));
    }

    #[test]
    fn test_check_for_zero_values_fail() {
        let validator = default_validator();
        let price = make_price(0.0, 1234567890);
        assert!(!validator.check_for_zero_values(&price));
    }

    #[test]
    fn test_check_for_percentage_change_within_tolerance() {
        let validator = default_validator();
        let prev = make_price(100.0, 123);
        let new = make_price(105.0, 124); // within 10%
        assert!(validator.check_for_percentage_change(&new, prev));
    }

    #[test]
    fn test_check_for_percentage_change_exceeds_tolerance() {
        let validator = default_validator();
        let prev = make_price(100.0, 123);
        let new = make_price(120.0, 124); // 20% increase
        assert!(!validator.check_for_percentage_change(&new, prev));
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
        let mut past = vec![];
        for i in 0..10 {
            past.push(make_price(100.0 + i as f32, 1000 + i));
        }
        let new = make_price(102.0, 2000);
        assert!(validator.check_for_statistical_outliers(&new, past));
    }

    #[test]
    fn test_check_for_statistical_outliers_rejects_outlier() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            past.push(make_price(1809.5 + i as f32, 1000 + i));
        }
        let outlier = make_price(1850.0, 2000);
        assert!(!validator.check_for_statistical_outliers(&outlier, past));
    }

    #[test]
    fn test_validate_passes_all_checks() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            past.push(make_price(100.0 + i as f32, 1000 + i));
        }
        let new = make_price(102.0, 2000);
        assert!(validator.validate(&new, past));
    }

    #[test]
    fn test_validate_fails_zero_check() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            past.push(make_price(100.0 + i as f32, 1000 + i));
        }
        let bad = make_price(0.0, 0);
        assert!(!validator.validate(&bad, past));
    }

    #[test]
    fn test_validate_fails_outlier_check() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            let mut price = make_price(100.0 + i as f32, 1000 + i);
            price.set_is_valid(true);
            past.push(price);
        }
        let bad = make_price(1000.0, 2000);
        assert!(!validator.validate(&bad, past));
    }

    #[test]
    fn test_validate_fails_percentage_check() {
        let validator = default_validator();
        let mut past = vec![];
        for i in 0..10 {
            let mut price = make_price(100.0 + i as f32, 1000 + i);
            price.set_is_valid(true);
            past.push(price);
        }
        let bad = make_price(120.0, 2000);
        assert!(!validator.validate(&bad, past));
    }
}
