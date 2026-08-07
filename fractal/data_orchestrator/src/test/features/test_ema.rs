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
mod ema_tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::component::SERIES_LENGTH;
    use crate::features::ema::EMA;
    use crate::features::feature::Feature;
    use fractal_common::enums::timescale::Timescale;

    #[test]
    fn test_ema_basic_calculation() {
        let period = 5;
        let mut ema = EMA::new(Timescale::M1, period);

        // Increasing sequence for predictable output
        let mut prices = [0.0f64; MAX_CANDLE_HISTORY];
        for (i, v) in (1..=(MAX_CANDLE_HISTORY as u32)).enumerate() {
            prices[i] = v as f64;
        }
        let result = ema.calculate(&crate::test::features::closes_to_prices(&prices));
        assert!(result.is_ok());

        let series = ema.get_feature_map();
        assert!(series.contains_key("EMA"));
        let ema_series = &series["EMA"];

        // Check values are in valid range
        for &v in ema_series.iter() {
            assert!(v > 0.0);
        }

        // Ensure values are increasing (due to rising price input)
        for i in 1..SERIES_LENGTH {
            assert!(ema_series[i] >= ema_series[i - 1]);
        }
    }

    #[test]
    fn test_ema_calc_ema_for_candle_logic() {
        let ema = EMA::new(Timescale::M1, 5);
        let current_price = 10.0;
        let previous_ema = 8.0;

        let result = ema.calc_ema_for_candle(&current_price, &previous_ema);
        let k = 2.0 / (5.0 + 1.0);
        let expected = (current_price * k) + (previous_ema * (1.0 - k));
        assert!((result - expected).abs() < 1e-6);
    }

    #[test]
    fn test_ema_initial_ema_via_sma_success() {
        let period = 5;
        let ema = EMA::new(Timescale::M1, period);
        let mut arr = [0.0f64; MAX_CANDLE_HISTORY];
        arr[0] = 1.0;
        arr[1] = 2.0;
        arr[2] = 3.0;
        arr[3] = 4.0;
        arr[4] = 5.0;
        let result = ema.calc_initial_ema_previous(&arr[0..5]);
        assert_eq!(result.unwrap(), 3.0);
    }

    #[test]
    fn test_ema_initial_ema_via_sma_failure() {
        let period = 5;
        let ema = EMA::new(Timescale::M1, period);
        let mut arr = [0.0f64; MAX_CANDLE_HISTORY];
        arr[0] = 1.0;
        arr[1] = 2.0;
        arr[2] = 3.0; // Only 3 elements set
        let result = ema.calc_initial_ema_previous(&arr[0..3]);
        assert!(result.is_err());
    }

    #[test]
    fn test_ema_feature_map() {
        let mut ema = EMA::new(Timescale::M1, 3);
        let mut prices = [0.0f64; MAX_CANDLE_HISTORY];
        for i in 0..(SERIES_LENGTH + 3) {
            prices[i] = 1.0;
        }
        ema.calculate(&crate::test::features::closes_to_prices(&prices)).unwrap();

        let map = ema.get_feature_map();
        assert!(map.contains_key("EMA"));
        assert_eq!(map["EMA"].len(), SERIES_LENGTH);
    }
}
