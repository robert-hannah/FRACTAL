// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::enums::timescale::Timescale;
use fractal_common::enums::ohlc::OHLC;

use pyo3::prelude::*;
use pyo3::{Python, Bound};
use pyo3::types::{PyDict, PyList};

// Local


pub fn price_series_to_py_dict<'py>(
    price_series_registry: &PriceSeriesRegistry,
    py: Python<'py>
) -> Bound<'py, PyDict> {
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

pub fn feature_series_to_py_dict<'py>(
    feature_set_registry: &FeatureSetRegistry,
    py: Python<'py>
) -> Bound<'py, PyDict> {
    let full_python_dict = PyDict::new_bound(py);
    for ts in Timescale::ALL.iter() {
        // Get the feature set for this timescale
        let feature_set = feature_set_registry.get_feature_set(ts);
        let feature_map = feature_set.get_all_features();

        // Create an inner dictionary for this timescale
        let ts_dict = PyDict::new_bound(py);

        for (feature_name, subfeatures) in feature_map.iter() {
            // Each subfeatures is a HashMap<String, [f32; SERIES_LENGTH]>
            let feature_dict = PyDict::new_bound(py);

            for (subfeature_name, series) in subfeatures.iter() {
                // Convert [f32; SERIES_LENGTH] into a Python list
                let py_list = PyList::new_bound(py, series.iter().copied());
                feature_dict.set_item(subfeature_name, py_list).unwrap();
            }

            ts_dict.set_item(feature_name, feature_dict).unwrap();
        }

        // Add to main dict under the timescale key
        full_python_dict.set_item(ts.to_string(), ts_dict).unwrap();
    }

    full_python_dict
}
