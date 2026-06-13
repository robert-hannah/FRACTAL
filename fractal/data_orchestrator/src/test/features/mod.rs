// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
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
