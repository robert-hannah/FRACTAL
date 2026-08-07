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
mod atr_tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::component::SERIES_LENGTH;
    use crate::features::atr::ATR;
    use crate::features::feature::Feature;
    use fractal_common::messages::price::Price;
    use fractal_common::enums::timescale::Timescale;

    /// Build a flat candle history where every OHLC field equals `value`.
    /// True Range is zero throughout, so ATR must be zero.
    fn flat_prices(value: f64) -> [Price; MAX_CANDLE_HISTORY] {
        std::array::from_fn(|_| Price::new(0, value, value, value, value, 0.0, 0))
    }

    /// Build a candle history with a constant high-low range and a flat close.
    /// Each candle: open = close = low = `base`, high = `base + spread`.
    /// With a flat previous close the True Range of every candle is exactly `spread`,
    /// so the smoothed ATR converges to (and stays at) `spread`.
    fn constant_range_prices(base: f64, spread: f64) -> [Price; MAX_CANDLE_HISTORY] {
        std::array::from_fn(|_| Price::new(0, base, base, base + spread, base, 0.0, 0))
    }

    #[test]
    fn test_atr_constant_input() {
        let mut atr = ATR::new(Timescale::M1, 14);
        let prices = flat_prices(50.0);
        let result = atr.calculate(&prices);
        assert!(result.is_ok());
        let values = atr.get_feature_map()["ATR"];
        for &val in values.iter() {
            assert_eq!(val, 0.0); // no range, no volatility
        }
    }

    #[test]
    fn test_atr_constant_range_converges_to_spread() {
        let spread = 4.0;
        let mut atr = ATR::new(Timescale::M1, 14);
        let prices = constant_range_prices(100.0, spread);
        let result = atr.calculate(&prices);
        assert!(result.is_ok());
        let values = atr.get_feature_map()["ATR"];
        // Every True Range equals `spread`, so Wilder's smoothing holds ATR at exactly `spread`.
        for &val in values.iter() {
            assert!((val - spread).abs() < 1e-9);
        }
    }

    #[test]
    fn test_atr_is_never_negative() {
        let mut atr = ATR::new(Timescale::M1, 14);
        // Alternating, gappy candles to exercise the high/low/prev-close branches of True Range.
        let prices: [Price; MAX_CANDLE_HISTORY] = std::array::from_fn(|i| {
            let base = 100.0 + (i % 7) as f64 * 3.0;
            let high = base + (i % 4) as f64;
            let low = base - (i % 3) as f64;
            let close = base + ((i % 5) as f64 - 2.0);
            Price::new(0, base, close, high, low, 0.0, 0)
        });
        atr.calculate(&prices).unwrap();
        let values = atr.get_feature_map()["ATR"];
        for &val in values.iter() {
            assert!(val >= 0.0); // ATR is an absolute range measure, always non-negative
        }
    }

    #[test]
    fn test_atr_higher_volatility_gives_higher_atr() {
        let mut calm = ATR::new(Timescale::M1, 14);
        let mut wild = ATR::new(Timescale::M1, 14);
        calm.calculate(&constant_range_prices(100.0, 2.0)).unwrap();
        wild.calculate(&constant_range_prices(100.0, 10.0)).unwrap();
        let calm_values = calm.get_feature_map()["ATR"];
        let wild_values = wild.get_feature_map()["ATR"];
        for i in 0..SERIES_LENGTH {
            assert!(wild_values[i] > calm_values[i]); // wider ranges -> larger ATR
        }
    }

    #[test]
    fn test_atr_feature_map() {
        let mut atr = ATR::new(Timescale::M1, 14);
        let prices = constant_range_prices(100.0, 3.0);
        atr.calculate(&prices).unwrap();

        let map = atr.get_feature_map();
        assert!(map.contains_key("ATR"));
        assert_eq!(map["ATR"].len(), SERIES_LENGTH);
    }

    #[test]
    fn test_atr_name_includes_period() {
        let atr = ATR::new(Timescale::M1, 14);
        assert_eq!(atr.get_name(), "ATR_14");
    }
}
