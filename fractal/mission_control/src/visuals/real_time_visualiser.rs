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

// Standard
use std::env;

// Package
use pyo3::prelude::*;
use pyo3::types::PyDict;

// Local
use crate::structs::context::Context;
use crate::visuals::mapping_functions::{
    price_series_to_py_dict,
    feature_series_to_py_dict,
    account_data_to_py_dict,
    trade_overview_to_py_dict,
    executed_trades_to_py_list
};


#[derive(Debug)]
pub struct RealTimeVisualiser {
    controller: Py<PyModule>
}

impl RealTimeVisualiser {
    pub fn new() -> Self {
        // This will fire on startup, allowing for instant crash if something is wrong
        // Set PYTHONPATH before Python attaches
        let package_dir = env::current_exe()
            .expect("Failed to get current executable path")
            .parent()
            .expect("Failed to get executable directory")
            .join("../../sub/fractal_visual_tools/")
            .canonicalize()
            .expect("Failed to canonicalize visualiser path");

        // println!("Resolved visualiser path: {}", package_dir.display());
        let venv_site_packages = package_dir.clone().join("venv/lib/python3.12/site-packages");
        let visualiser_parent = package_dir.clone();

        let current_pythonpath = env::var("PYTHONPATH").unwrap_or_default();
        let new_pythonpath = format!(
            "{}:{}:{}", // Format: site-packages:package_parent:existing_path
            venv_site_packages.display(),
            visualiser_parent.display(),
            current_pythonpath
        );
        unsafe {
            env::set_var("PYTHONPATH", new_pythonpath);
        }
        // println!("Set PYTHONPATH to: {}", env::var("PYTHONPATH").unwrap());

        Python::with_gil(|py| {
            let visualiser_module = PyModule::import_bound(py, "real_time_visualiser")
                .expect("Failed to import Python visualiser module");

            log::debug!("Loaded Python visualiser: {:?}", visualiser_module.name().unwrap());

            visualiser_module.getattr("start_visual").unwrap()
                .call0().unwrap();

            Self {
                controller: visualiser_module.into(),
            }
        })
    }

    // Push new data to the visualiser.
    pub fn update(&self, context: &Context) {
        Python::with_gil(|py| {
            let candles = match context.get_latest_prices() {
                Some(prices) => price_series_to_py_dict(prices, py),
                None => PyDict::new_bound(py),
            };

            let features = match context.get_latest_features() {
                Some(features) => feature_series_to_py_dict(features, py),
                None => PyDict::new_bound(py),
            };

            let account_data = match context.get_account_data() {
                Some(account_data) => account_data_to_py_dict(account_data, py),
                None => PyDict::new_bound(py),
            };

            let trade_overview = match context.get_trade_overview() {
                Some(trade_overview) => trade_overview_to_py_dict(
                    trade_overview, context.get_runtime_metrics(), py
                ),
                None => PyDict::new_bound(py),
            };

            let trade_log = executed_trades_to_py_list(context.get_trade_history(), py);

            self.controller.getattr(py, "update_data")
                .unwrap()
                .call1(py, (candles, features, account_data, trade_overview, trade_log))
                .unwrap();
        })
    }
}
