// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::{
    price_series_registry::PriceSeriesRegistry,
    feature_set_registry::FeatureSetRegistry,
    account_data_context::AccountDataContext,
    trade_overview_context::TradeOverviewContext
};
use fractal_common::enums::timescale::Timescale;
use fractal_common::enums::ohlc::OHLC;

use pyo3::prelude::*;
use pyo3::{Python, Bound};
use pyo3::types::{PyDict, PyList};

// Local
use crate::structs::runtime_metrics::RuntimeMetrics;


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

pub fn account_data_to_py_dict<'py>(
    account_data_context: &AccountDataContext,
    py: Python<'py>
) -> Bound<'py, PyDict> {
    let full_python_dict = PyDict::new_bound(py);
    full_python_dict.set_item("total_account_value", account_data_context.get_total_account_value()).unwrap();
    full_python_dict.set_item("account_value_available", account_data_context.get_account_value_available()).unwrap();
    full_python_dict.set_item("capital_deployed", account_data_context.get_capital_deployed()).unwrap();
    full_python_dict.set_item("current_leverage", account_data_context.get_current_leverage()).unwrap();
    full_python_dict.set_item("full_notional_exposure", account_data_context.get_full_notional_exposure()).unwrap();
    full_python_dict.set_item("equity", account_data_context.get_equity()).unwrap();
    full_python_dict.set_item("margin_rate", account_data_context.get_margin_rate()).unwrap();
    full_python_dict.set_item("unrealised_pnl", account_data_context.get_unrealised_pnl()).unwrap();
    full_python_dict.set_item("used_margin", account_data_context.get_used_margin()).unwrap();
    full_python_dict.set_item("margin_level", account_data_context.get_margin_level()).unwrap();
    full_python_dict.set_item("margin_call_level", account_data_context.get_margin_call_level()).unwrap();
    full_python_dict
}

pub fn trade_overview_to_py_dict<'py>(
    trade_overview_context: &TradeOverviewContext,
    runtime_metrics: &RuntimeMetrics,
    py: Python<'py>
) -> Bound<'py, PyDict> {
    let full_python_dict = PyDict::new_bound(py);
    log::debug!("Value in active trades: {:?} | Value in pending trades: {:?} | Long trades active or pending count: {:?} | Short trades active or pending count: {:?}", trade_overview_context.get_value_in_active_trades(), trade_overview_context.get_value_in_pending_trades(), trade_overview_context.get_long_trades_active_or_pending_count(), trade_overview_context.get_short_trades_active_or_pending_count(),);
    full_python_dict.set_item("value_in_active_trades", trade_overview_context.get_value_in_active_trades()).unwrap();
    full_python_dict.set_item("active_trade_count", trade_overview_context.get_active_trade_count()).unwrap();
    full_python_dict.set_item("value_in_pending_trades", trade_overview_context.get_value_in_pending_trades()).unwrap();
    full_python_dict.set_item("pending_trade_count", trade_overview_context.get_pending_trade_count()).unwrap();
    full_python_dict.set_item("long_trades_active_or_pending_count", trade_overview_context.get_long_trades_active_or_pending_count()).unwrap();
    full_python_dict.set_item("short_trades_active_or_pending_count", trade_overview_context.get_short_trades_active_or_pending_count()).unwrap();
    full_python_dict.set_item("all_trades_active_or_pending_count", trade_overview_context.get_all_trades_active_or_pending_count()).unwrap();
    full_python_dict.set_item("total_runtime_realised_pnl", runtime_metrics.get_total_runtime_realised_pnl()).unwrap();
    full_python_dict.set_item("best_trade_pnl", runtime_metrics.get_best_trade_pnl()).unwrap();
    full_python_dict.set_item("worst_trade_pnl", runtime_metrics.get_worst_trade_pnl()).unwrap();
    full_python_dict.set_item("win_rate", runtime_metrics.get_win_rate()).unwrap();
    full_python_dict.set_item("closed_trade_count", runtime_metrics.get_closed_trade_count()).unwrap();
    full_python_dict
}
