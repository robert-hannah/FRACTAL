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

mod test_atr;
mod test_ema;
mod test_macd;
mod test_rsi;
mod test_sma;

/// Test helper: build a full OHLC `Price` history from an array of close prices.
///
/// Every OHLC field of each candle is set to the corresponding close value, which leaves
/// close-only indicators (SMA/EMA/RSI/MACD) producing exactly the same results they did
/// when `calculate` consumed a bare close-price array.
#[cfg(test)]
pub fn closes_to_prices(
    closes: &[f64; crate::component::MAX_CANDLE_HISTORY],
) -> [fractal_common::messages::price::Price; crate::component::MAX_CANDLE_HISTORY] {
    use fractal_common::messages::price::Price;
    std::array::from_fn(|i| Price::new(0, closes[i], closes[i], closes[i], closes[i], 0.0, 0))
}
