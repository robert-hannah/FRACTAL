// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------


#[cfg(test)]
mod rsi_tests {
    use fractal_common::enums::feature_type::FeatureType;
    use fractal_common::enums::timescale::Timescale;
    use crate::features::feature::Feature;
    use crate::features::rsi::RSI;
    use crate::component::SERIES_LENGTH;
    use crate::component::MAX_CANDLE_HISTORY;


    #[test]
    fn test_rsi_constant_input() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let prices:[f32; MAX_CANDLE_HISTORY] = [50.0; MAX_CANDLE_HISTORY]; // All prices are the same
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert_eq!(val, 50.0); // no gain/loss, neutral RSI
        }
    }

    #[test]
    fn test_rsi_uptrend() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let mut prices: [f32; MAX_CANDLE_HISTORY] = {
            let mut arr = [0.0; MAX_CANDLE_HISTORY];
            for (i, val) in (0..MAX_CANDLE_HISTORY).map(|i| i as f32).enumerate() {
                arr[i] = val;
            }
            arr
        };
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
        let mut rsi = RSI::new(Timescale::M1, 14);
        let prices: [f32; MAX_CANDLE_HISTORY] = {
            let mut arr = [0.0; MAX_CANDLE_HISTORY];
            for (i, val) in (0..MAX_CANDLE_HISTORY).map(|i| i as f32).enumerate().rev() {
                arr[i] = val;
            }
            arr
        };
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val < 50.0); // downtrend should result in RSI < 50
        }
    }

    #[test]
    fn test_rsi_typical_value() {
        let mut rsi = RSI::new(Timescale::M1, 14);
        let prices: [f32; MAX_CANDLE_HISTORY] = {
            let mut arr = [0.0; MAX_CANDLE_HISTORY];
            for i in (0..MAX_CANDLE_HISTORY).step_by(2) {
                arr[i] += 1.0;
            }
            arr
        };
        let result = rsi.calculate(&prices);
        assert!(result.is_ok());
        let values = rsi.get_feature_map()["RSI"];
        for &val in values.iter() {
            assert!(val >= 0.0 && val <= 100.0); // RSI always bounded
        }
    }

    #[test]
    fn test_rsi_feature_type_and_map() {
        let mut rsi = RSI::new(Timescale::M1, 3);
         let prices: [f32; MAX_CANDLE_HISTORY] = [1.0; MAX_CANDLE_HISTORY];
        rsi.calculate(&prices).unwrap();

        assert_eq!(rsi.get_feature_type(), &FeatureType::RSI);

        let map = rsi.get_feature_map();
        assert!(map.contains_key("RSI"));
        assert_eq!(map["RSI"].len(), SERIES_LENGTH);
    }
}
