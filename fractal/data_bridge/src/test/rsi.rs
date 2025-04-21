// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------


#[cfg(test)]
mod rsi_tests {
    use crate::features::rsi::RSI;
    use crate::features::traits::Feature;
    
    const _SERIES_LENGTH: usize = 32;


    #[test]
    fn test_rsi_constant_input() {
        let mut rsi = RSI::new("RSI_Const", 14);
        let prices = vec![50.0; _SERIES_LENGTH + 14 + 1]; // +1 for delta window
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert_eq!(val, 50.0); // no gain/loss, neutral RSI
        }
    }

    #[test]
    fn test_rsi_uptrend() {
        let mut rsi = RSI::new("RSI_Up", 14);
        let mut prices: Vec<f32> = (0..(_SERIES_LENGTH + 14 + 1)).map(|i| i as f32).collect();
        prices.reverse(); // newest first
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val > 50.0); // uptrend should result in RSI > 50
        }
    }

    #[test]
    fn test_rsi_downtrend() {
        let mut rsi = RSI::new("RSI_Down", 14);
        let mut prices: Vec<f32> = (0..(_SERIES_LENGTH + 14 + 1)).map(|i| (100 - i) as f32).collect();
        prices.reverse(); // newest first
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val < 50.0); // downtrend should result in RSI < 50
        }
    }

    #[test]
    fn test_rsi_insufficient_data() {
        let mut rsi = RSI::new("RSI_Short", 14);
        let prices = vec![42.0; _SERIES_LENGTH]; // too short
        let result = rsi.calculate(&prices);
        assert!(result.is_err());
    }

    #[test]
    fn test_rsi_typical_value() {
        let mut rsi = RSI::new("RSI_Typical", 14);
        let mut prices = vec![45.0; _SERIES_LENGTH + 14 + 1];
        // simulate alternating gains and losses
        for i in (0..prices.len()).step_by(2) {
            prices[i] += 1.0;
        }
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val >= 0.0 && val <= 100.0); // RSI always bounded
        }
    }
}
