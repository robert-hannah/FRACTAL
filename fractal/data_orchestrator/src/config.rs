// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#![allow(dead_code)]

// Standard
use std::collections::HashMap;

// Package
use hyperion_framework::containerisation::traits::{ContainerIdentidy, LogLevel};
use serde::{Deserialize, Serialize};

// Top level configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub container: Container,
    pub logging: Logging,
    pub component: Component,
}

// Container configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Container {
    pub name: String,
    pub version: String,
    pub version_title: String,
    pub software_collection: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Logging {
    pub level: String,
}

// Traits
impl ContainerIdentidy for Config {
    fn container_identity(&self) -> HashMap<String, String> {
        let mut identity = HashMap::new();
        identity.insert("name".to_string(), self.container.name.clone());
        identity.insert("version".to_string(), self.container.version.clone());
        identity.insert(
            "version_title".to_string(),
            self.container.version_title.clone(),
        );
        identity.insert(
            "software_collection".to_string(),
            self.container.software_collection.clone(),
        );
        identity
    }
}

impl LogLevel for Config {
    fn log_level(&self) -> &str {
        &self.logging.level
    }
}

// Component configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Component {
    pub active_tickers: String,
    pub data_source: String,
    pub record_registries_to_json: bool,
    pub output_to_signal_engine: bool,
    pub kraken_ws_params: KrakenWsParams,
    pub csv_reader_params: CSVReaderParams,
    pub input_data_directive: InputDataDirective,
    pub price_data_validation: PriceDataValidation,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KrakenWsParams {
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CSVReaderParams {
    pub file_path: String,
    pub delimiter: char,
    pub fast_forward: bool,
    pub fast_forward_minute_count: usize,
    pub delay_ms: u64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InputDataDirective {
    #[serde(rename = "security")]
    pub securities: Vec<Security>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Security {
    #[serde(rename = "@ticker")]
    pub ticker: String,

    #[serde(rename = "timescale")]
    pub timescales: Vec<Timescale>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Timescale {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "feature")]
    pub features: Vec<Feature>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Feature {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "feature_parameter")]
    pub params: Vec<FeatureParameter>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeatureParameter {
    #[serde(rename = "@name")]
    pub name: String,

    #[serde(rename = "#text")]
    pub value: usize,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceDataValidation {
    pub percentage_tolerance: f32,
    pub modified_z_score_threshold: f32,
    pub min_history_size: usize,
    pub validate_continuous_history: bool,
}
