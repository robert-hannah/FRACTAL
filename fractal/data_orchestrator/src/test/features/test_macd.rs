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
mod macd_tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::component::SERIES_LENGTH;
    use crate::features::feature::Feature;
    use crate::features::macd::MACD;
    use fractal_common::enums::timescale::Timescale;

    #[test]
    fn test_macd_successful_calculation() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);

        // Create a simple linear increase to simulate rising price
        let prices: [f64; MAX_CANDLE_HISTORY] = (1..=(MAX_CANDLE_HISTORY as u32))
            .map(|x| x as f64)
            .collect::<Vec<_>>()
            .try_into()
            .expect("Wrong number of elements");

        let result = macd.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());

        let feature_map = macd.get_feature_map();
        assert_eq!(feature_map.len(), 3);
        assert!(feature_map.contains_key("MACD"));
        assert!(feature_map.contains_key("SIGNAL"));
        assert!(feature_map.contains_key("HISTOGRAM"));

        // MACD values should not all be zero
        for &val in feature_map["MACD"].iter() {
            assert_ne!(val, 0.0);
        }
    }

    // #[test]
    // fn test_macd_insufficient_input() {
    //     let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
    //     let short_prices = vec![1.0; SERIES_LENGTH + 25]; // Intentionally too short

    //     let result = macd.calculate(&short_prices);
    //     assert!(result.is_err());
    // }

    #[test]
    fn test_macd_histogram_consistency() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let prices: [f64; MAX_CANDLE_HISTORY] = [100.0; MAX_CANDLE_HISTORY]; // All prices are the same

        let result = macd.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());

        let map = macd.get_feature_map();
        let macd_series = map["MACD"];
        let signal_series = map["SIGNAL"];
        let histogram = map["HISTOGRAM"];

        // Histogram should equal MACD - SIGNAL
        for i in 0..SERIES_LENGTH {
            let expected = macd_series[i] - signal_series[i];
            assert!((histogram[i] - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn test_macd_feature_map() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let prices: [f64; MAX_CANDLE_HISTORY] = [1.0; MAX_CANDLE_HISTORY]; // All prices are the same
        macd.calculate(&crate::test::features::closes_to_prices(&prices)).unwrap();

        let map = macd.get_feature_map();
        assert!(map.contains_key("MACD"));
        assert_eq!(map["MACD"].len(), SERIES_LENGTH);
    }

    #[test]
    fn test_macd_values_on_constant_input() {
        let mut macd = MACD::new(Timescale::M1, 12, 26, 9);
        let prices: [f64; MAX_CANDLE_HISTORY] = [100.0; MAX_CANDLE_HISTORY]; // All prices are the same

        let result = macd.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());

        let map = macd.get_feature_map();
        let macd_series = map["MACD"];
        let signal_series = map["SIGNAL"];
        let histogram = map["HISTOGRAM"];

        // All values should be ~0 for constant input
        for i in 0..SERIES_LENGTH {
            assert!(macd_series[i].abs() < 1e-3);
            assert!(signal_series[i].abs() < 1e-3);
            assert!(histogram[i].abs() < 1e-3);
        }
    }
}
