// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#![allow(dead_code)]

// Standard
use std::collections::HashMap;

// Package
use hyperion_framework::containerisation::traits::{ContainerIdentidy, LogLevel};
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
    pub software_collection: String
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
    pub enabled: bool,
    pub log_directory: String,
}
