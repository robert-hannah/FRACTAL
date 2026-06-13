// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod rsi_tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::component::SERIES_LENGTH;
    use crate::features::feature::Feature;
    use crate::features::rsi::RSI;
    use fractal_common::enums::timescale::Timescale;

    #[test]
    fn test_rsi_constant_input() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let prices: [f64; MAX_CANDLE_HISTORY] = [50.0; MAX_CANDLE_HISTORY]; // All prices are the same
        let result = rsi.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert_eq!(val, 50.0); // no gain/loss, neutral RSI
        }
    }

    #[test]
    fn test_rsi_uptrend() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let mut prices: [f64; MAX_CANDLE_HISTORY] = {
            let mut arr = [0.0; MAX_CANDLE_HISTORY];
            for (i, val) in (0..MAX_CANDLE_HISTORY).map(|i| i as f64).enumerate() {
                arr[i] = val;
            }
            arr
        };
        prices.reverse(); // newest first
        let result = rsi.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val > 50.0); // uptrend should result in RSI > 50
        }
    }

    #[test]
    fn test_rsi_downtrend() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let prices: [f64; MAX_CANDLE_HISTORY] = {
            let mut arr = [0.0; MAX_CANDLE_HISTORY];
            for (i, val) in (0..MAX_CANDLE_HISTORY).map(|i| i as f64).enumerate().rev() {
                arr[i] = val;
            }
            arr
        };
        let result = rsi.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val < 50.0); // downtrend should result in RSI < 50
        }
    }

    #[test]
    fn test_rsi_typical_value() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let prices: [f64; MAX_CANDLE_HISTORY] = {
            let mut arr = [0.0; MAX_CANDLE_HISTORY];
            for i in (0..MAX_CANDLE_HISTORY).step_by(2) {
                arr[i] += 1.0;
            }
            arr
        };
        let result = rsi.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val >= 0.0 && val <= 100.0); // RSI always bounded
        }
    }

    #[test]
    fn test_rsi_feature_map() {
        let mut rsi = RSI::new(Timescale::M1, 3);
        let prices: [f64; MAX_CANDLE_HISTORY] = [1.0; MAX_CANDLE_HISTORY];
        rsi.calculate(&crate::test::features::closes_to_prices(&prices)).unwrap();

        let map = rsi.get_feature_map();
        assert!(map.contains_key("RSI"));
        assert_eq!(map["RSI"].len(), SERIES_LENGTH);
    }
}
