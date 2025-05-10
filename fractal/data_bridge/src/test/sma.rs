// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------


#[cfg(test)]
mod sma_tests {
    use fractal_common::enums::feature_type::FeatureType;
    use fractal_common::enums::timescale::Timescale;
    use crate::features::sma::SMA;
    use crate::features::traits::Feature;
    
    const _SERIES_LENGTH: usize = 32;


    #[test]
    fn test_sma_basic_calculation() {
        let period = 3;
        let mut sma = SMA::new(Timescale::M1, period);

        // Price series: 3-period SMA of [3, 2, 1] = 2.0
        let prices: Vec<f32> = (1..=(period + _SERIES_LENGTH) as u32).rev().map(|x| x as f32).collect();
        let result = sma.calculate(&prices);

        assert!(result.is_ok());
        for i in 0.._SERIES_LENGTH {
            let expected = (prices[i] + prices[i + 1] + prices[i + 2]) / period as f32;
            assert_eq!(sma.get_feature_map()["SMA"][i], expected);
        }
    }

    #[test]
    fn test_sma_calc_sma_for_candle_valid() {
        let sma = SMA::new(Timescale::M1, 3);
        let result = sma.calc_sma_for_candle(&[3.0, 2.0, 1.0]);
        assert_eq!(result.unwrap(), 2.0);
    }

    #[test]
    fn test_sma_calc_sma_for_candle_too_short() {
        let sma = SMA::new(Timescale::M1, 4);
        let result = sma.calc_sma_for_candle(&[3.0, 2.0, 1.0]);
        assert!(result.is_err());
    }

    #[test]
    fn test_sma_feature_type_and_map() {
        let mut sma = SMA::new(Timescale::M1, 3);
        let prices = vec![1.0; 3 + _SERIES_LENGTH];
        let _ = sma.calculate(&prices);

        assert_eq!(sma.get_feature_type(), &FeatureType::SMA);
        let map = sma.get_feature_map();
        assert!(map.contains_key("SMA"));
        assert_eq!(map["SMA"].len(), _SERIES_LENGTH);
        assert_eq!(map["SMA"], [1.0; _SERIES_LENGTH]);
    }

    #[test]
    fn test_sma_calculate_insufficient_data() {
        let period = 10;
        let mut sma = SMA::new(Timescale::M1, period);
        let prices = vec![1.0; _SERIES_LENGTH + period - 1]; // One too short
        let result = sma.calculate(&prices);
        assert!(result.is_err());
    }
}
