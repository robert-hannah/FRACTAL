// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#![allow(dead_code)]

// Standard
use std::collections::HashMap;

// Package
use hyperion_framework::containerisation::traits::{ContainerIdentidy, HeartbeatConfigProvider, LogLevel};
use hyperion_framework::heartbeat::config::{HeartbeatConfig, HeartbeatXml};
use serde::{Deserialize, Serialize};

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
    pub csv_reader_params: CSVReaderParams,
    pub trading_desk_params: TradingDeskParams,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CSVReaderParams {
    pub file_path: String,
    pub delimiter: char,
    pub fast_forward: bool,
    pub fast_forward_minute_count: usize,
    pub delay_ms: u64
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TradingDeskParams {
    pub starting_capital: f64,
    pub leverage: f64,
    pub margin_rate: f64,
    pub margin_call_level: f64,
    pub active_ticker: String,      // Must match a known Ticker variant, e.g. "BTCUSD"
    pub random_seed: u64,           // Seed for the trading desk's RNG — fixed for reproducible runs
}
