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
mod sma_tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::component::SERIES_LENGTH;
    use crate::features::feature::Feature;
    use crate::features::sma::SMA;
    use fractal_common::enums::timescale::Timescale;

    #[test]
    fn test_sma_basic_calculation() {
        let period = 3;
        let mut sma = SMA::new(Timescale::M1, period);

        // Price series: 3-period SMA of [3, 2, 1] = 2.0
        let mut prices = [0.0f64; MAX_CANDLE_HISTORY];
        let price_vec: Vec<f64> = (1..=(period + SERIES_LENGTH) as u32)
            .rev()
            .map(|x| x as f64)
            .collect();
        for (i, v) in price_vec.iter().enumerate() {
            prices[i] = *v;
        }
        let result = sma.calculate(&crate::test::features::closes_to_prices(&prices));

        assert!(result.is_ok());
        for i in 0..SERIES_LENGTH {
            let expected = (prices[i] + prices[i + 1] + prices[i + 2]) / period as f64;
            assert_eq!(sma.get_feature_map()["SMA"][i], expected);
        }
    }

    #[test]
    fn test_sma_calc_sma_for_candle_valid() {
        let sma = SMA::new(Timescale::M1, 3);
        let mut arr = [0.0f64; MAX_CANDLE_HISTORY];
        arr[0] = 3.0;
        arr[1] = 2.0;
        arr[2] = 1.0;
        let result = sma.calc_sma_for_candle(&arr[0..3]);
        assert_eq!(result.unwrap(), 2.0);
    }

    #[test]
    fn test_sma_calc_sma_for_candle_too_short() {
        let sma = SMA::new(Timescale::M1, 4);
        let mut arr = [0.0f64; MAX_CANDLE_HISTORY];
        arr[0] = 3.0;
        arr[1] = 2.0;
        arr[2] = 1.0;
        let result = sma.calc_sma_for_candle(&arr[0..3]);
        assert!(result.is_err());
    }

    #[test]
    fn test_sma_feature_map() {
        let mut sma = SMA::new(Timescale::M1, 3);
        let mut prices = [0.0f64; MAX_CANDLE_HISTORY];
        for i in 0..(3 + SERIES_LENGTH) {
            prices[i] = 1.0;
        }
        let _ = sma.calculate(&crate::test::features::closes_to_prices(&prices));
        
        let map = sma.get_feature_map();
        assert!(map.contains_key("SMA"));
        assert_eq!(map["SMA"].len(), SERIES_LENGTH);
        assert_eq!(map["SMA"], [1.0; SERIES_LENGTH]);
    }
}
