// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::enums::timescale::Timescale;
use fractal_common::enums::ohlc::OHLC;

use pyo3::prelude::*;
use pyo3::{Python, Bound};
use pyo3::types::{PyDict, PyList};

//  Local


pub fn price_series_to_py_dict<'py>(price_series_registry: &PriceSeriesRegistry, py: Python<'py>) -> Bound<'py, PyDict> {
    let full_python_dict = PyDict::new_bound(py);
    for ts in Timescale::ALL.iter() {
        let mut candles_from_ts_vec = Vec::new();
        let price_series = price_series_registry.get_price_series(ts);
        for price in price_series.get_prices().iter() {
            let candle = PyDict::new_bound(py);

            candle.set_item("timestamp_ms", price.get_timestamp_ms()).unwrap();
            candle.set_item("open", price.get(OHLC::Open)).unwrap();
            candle.set_item("high", price.get(OHLC::High)).unwrap();
            candle.set_item("low", price.get(OHLC::Low)).unwrap();
            candle.set_item("close", price.get(OHLC::Close)).unwrap();
            candle.set_item("volume", price.get(OHLC::Volume)).unwrap();
            candles_from_ts_vec.push(candle);
        }
        let candles_from_ts = PyList::new_bound(py, candles_from_ts_vec);
        full_python_dict.set_item(ts.to_string(), candles_from_ts).unwrap();
    }
    full_python_dict
}
