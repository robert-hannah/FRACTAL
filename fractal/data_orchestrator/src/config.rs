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

#![allow(dead_code)]

// Standard
use std::collections::HashMap;

// Package
use hyperion_framework::containerisation::traits::{ContainerIdentidy, HeartbeatConfigProvider, LogLevel};
use hyperion_framework::heartbeat::config::{HeartbeatConfig, HeartbeatXml};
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
    #[serde(default)]
    pub heartbeat: Option<HeartbeatXml>,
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

impl HeartbeatConfigProvider for Config {
    fn heartbeat_config(&self) -> Option<HeartbeatConfig> {
        self.container.heartbeat.as_ref().and_then(|h| h.to_config())
    }
}

// Component configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Component {
    pub active_tickers: String,
    pub record_registries_to_json: bool,
    pub input_data_directive: InputDataDirective,
    pub price_data_validation: PriceDataValidation,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PriceDataValidation {
    pub candle_continuity_enabled: bool,
    pub candle_continuity_tolerance_percentage: f64,
    pub modified_z_score_threshold: f64,
    pub outlier_detection_enabled: bool,
    pub candle_geometry_check_enabled: bool,
    pub min_history_size: usize,
    pub validation_history_size: usize,
    pub validate_continuous_history_all: bool,
    pub validate_continuous_history_m1: bool,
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
