// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------


#[cfg(test)]
mod macd_tests {
    use fractal_common::enums::feature_type::FeatureType;
    use fractal_common::enums::timescale::Timescale;
    use crate::features::macd::MACD;
    use crate::features::traits::Feature;
    
    const _SERIES_LENGTH: usize = 32;


    #[test]
    fn test_macd_successful_calculation() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        
        // Create a simple linear increase to simulate rising price
        let prices: Vec<f32> = (1..=(_SERIES_LENGTH + 26 + 9)).map(|x| x as f32).collect();

        let result = macd.calculate(&prices);
        assert!(result.is_ok());

        let feature_map = macd.get_feature_map();
        assert_eq!(feature_map.len(), 3);
        assert!(feature_map.contains_key("MACD"));
        assert!(feature_map.contains_key("SIGNAL"));
        assert!(feature_map.contains_key("HISTOGRAM"));

        // MACD values should not all be zero
        for &val in feature_map["MACD"].iter() {
            assert!(val != 0.0);
        }
    }

    #[test]
    fn test_macd_insufficient_input() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let short_prices = vec![1.0; _SERIES_LENGTH + 25]; // Intentionally too short

        let result = macd.calculate(&short_prices);
        assert!(result.is_err());
    }

    #[test]
    fn test_macd_histogram_consistency() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let prices: Vec<f32> = vec![100.0; _SERIES_LENGTH + 26 + 9]; // Flat prices

        let result = macd.calculate(&prices);
        assert!(result.is_ok());

        let map = macd.get_feature_map();
        let macd_series = map["MACD"];
        let signal_series = map["SIGNAL"];
        let histogram = map["HISTOGRAM"];

        // Histogram should equal MACD - SIGNAL
        for i in 0.._SERIES_LENGTH {
            let expected = macd_series[i] - signal_series[i];
            assert!((histogram[i] - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn test_macd_feature_type_and_map() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let prices = vec![1.0; _SERIES_LENGTH + 26 + 9];
        macd.calculate(&prices).unwrap();

        assert_eq!(macd.get_feature_type(), &FeatureType::MACD);

        let map = macd.get_feature_map();
        assert!(map.contains_key("MACD"));
        assert_eq!(map["MACD"].len(), _SERIES_LENGTH);
    }

    #[test]
    fn test_macd_values_on_constant_input() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let prices = vec![100.0; _SERIES_LENGTH + 26 + 9];

        let result = macd.calculate(&prices);
        assert!(result.is_ok());

        let map = macd.get_feature_map();
        let macd_series = map["MACD"];
        let signal_series = map["SIGNAL"];
        let histogram = map["HISTOGRAM"];

        // All values should be ~0 for constant input
        for i in 0.._SERIES_LENGTH {
            assert!(macd_series[i].abs() < 1e-3);
            assert!(signal_series[i].abs() < 1e-3);
            assert!(histogram[i].abs() < 1e-3);
        }
    }
}
