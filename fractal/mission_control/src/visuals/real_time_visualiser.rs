// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::{env, path::PathBuf};

// Package
// uses fractal_common::messages::feature_set_registry::FeatureSetRegistry;
// use fractal_common::messages::price_series_registry::PriceSeriesRegistry;

use pyo3::prelude::*;
use pyo3::types::PyList;

//  Local
use crate::stores::context::Context;


#[derive(Debug)]
pub struct RealTimeVisualiser {
    controller: Py<PyModule>
}

impl RealTimeVisualiser {
    pub fn new() -> Self {
        // This will fire on startup, allowing for instant crash if something is wrong

        // Set PYTHONPATH before Python attaches
        let package_dir = std::env::current_exe()
            .expect("Failed to get current executable path")
            .parent()
            .expect("Failed to get executable directory")
            .join("../../sub/fractal_visual_tools/")
            .canonicalize()
            .expect("Failed to canonicalize visualiser path");

        println!("Resolved visualiser path: {}", package_dir.display());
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

        println!("Set PYTHONPATH to: {}", env::var("PYTHONPATH").unwrap());

        Python::with_gil(|py| {
            let visualiser_module = PyModule::import_bound(py, "real_time_visualiser")
                .expect("Failed to import Python visualiser module");

            println!("Loaded Python visualiser: {:?}", visualiser_module.name().unwrap());

            visualiser_module.getattr("start_visual").unwrap()
                .call0().unwrap();

            Self {
                controller: visualiser_module.into(),
            }
        })
    }

    // Start the visualiser window.
    // pub fn start(&self) {
    //     Python::attach(|py| {
    //         let module = self.controller.as_ref();
    //         module.getattr(py, "start_visual")
    //             .unwrap()
    //             .call0(py)
    //             .unwrap();
    //     });
    //
    //     // builtins.getattr("start_visual")
    //     //     .unwrap()
    //     //     .call0()
    //     //     .unwrap();
    // }
    //
    // /// Stop the visualiser.
    // pub fn stop(&self) {
    //     Python::attach(|py| {
    //         let module = self.controller.as_ref();
    //         module.getattr(py, "stop_visual")
    //             .unwrap()
    //             .call0(py)
    //             .unwrap();
    //     })
    // }

    // Push new candle data to the visualiser.
    // pub fn update(&self, _context: &Context) {
    //     log::debug!("MC has received intact price/feature pair");
    //     Python::attach(|py| {
    //         let module = self.controller.as_ref();
    //         let elements: Vec<i32> = vec![0, 1, 2, 3, 4, 5];
    //         let list = PyList::new(py, elements).unwrap();
    //         module.getattr(py, "update_data")
    //             .unwrap()
    //             .call1(py, (list,))
    //             .unwrap();
    //     })
    // }
}
