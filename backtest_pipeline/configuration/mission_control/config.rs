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
use serde::Deserialize;

// Local

// Config
#[derive(Debug, Deserialize)]
pub struct Config {
    pub container: ContainerID,
    pub logging: Logging,
    pub component: Component
}

#[derive(Debug, Deserialize)]
pub struct ContainerID {
    pub name: String,
    pub version: String,
    pub version_title: String,
    pub software_collection: String,
    #[serde(default)]
    pub heartbeat: Option<HeartbeatXml>,
}

#[derive(Debug, Deserialize)]
pub struct Logging {
    pub level: String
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

#[derive(Debug, Deserialize)]
pub struct Component {
    pub run_visualiser: bool,
    pub context: Context,
    pub csv_logging: CsvLogging,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Context {
    pub max_context_trades: usize
}

#[derive(Debug, Clone, Deserialize)]
pub struct CsvLogging {
    pub trades: TradesCsvLogTarget,
    pub account: CsvLogTarget,
    pub status: CsvLogTarget,
}

impl CsvLogging {
    /// True if at least one CSV log type is enabled.
    pub fn any_enabled(&self) -> bool {
        self.trades.enabled || self.account.enabled || self.status.enabled
    }
}

/// Toggle and output file path (including filename) for a single CSV log type.
#[derive(Debug, Clone, Deserialize)]
pub struct CsvLogTarget {
    pub enabled: bool,
    pub file_path: String,
}

/// The trades CSV log target. Adds `condensed`: when true, the trades file records only
/// completed trades (closed / abandoned) with a reduced column set, to save disk space.
#[derive(Debug, Clone, Deserialize)]
pub struct TradesCsvLogTarget {
    pub enabled: bool,
    pub file_path: String,
    pub condensed: bool,
}
