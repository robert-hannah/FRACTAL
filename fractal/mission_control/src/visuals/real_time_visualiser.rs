// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::env;

// Package
use pyo3::prelude::*;

// Local
use crate::stores::context::Context;
use crate::visuals::mapping_functions::{price_series_to_py_dict, feature_series_to_py_dict};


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
        let venv_site_packages = package_dir.clone().join("venv/lib/python3.11/site-packages");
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

    // Push new candle data to the visualiser.
    pub fn update(&self, context: &Context) {
        log::debug!("Updated visualiser with intact price/feature pair");
        Python::with_gil(|py| {
            let candles = price_series_to_py_dict(&context.get_latest_prices(), py);
            let features = feature_series_to_py_dict(context.get_latest_features(), py);
            self.controller.getattr(py, "update_data")
                .unwrap()
                .call1(py, (candles, features))
                .unwrap();
        })
    }
}
