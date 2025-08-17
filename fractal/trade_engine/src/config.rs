// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#![allow(dead_code)]

// Standard
use std::collections::HashMap;

// Package
use hyperion_framework::containerisation::traits::{ContainerIdentidy, LogLevel};
use serde::Deserialize;

// Top level configuration
#[derive(Debug, Deserialize)]
pub struct Config {
    pub container: Container,
    pub logging: Logging,
    pub component: Component,
}

// Container configuration
#[derive(Debug, Deserialize)]
pub struct Container {
    pub name: String,
    pub version: String,
    pub version_title: String,
    pub software_collection: String,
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

// Component configuration
#[derive(Debug, Deserialize)]
pub struct Component {
    pub agents: Agents,
}

#[derive(Debug, Deserialize)]
pub struct Agents {
    #[serde(rename = "agent")]
    pub agent_vec: Vec<Agent>,
}

#[derive(Debug, Deserialize)]
pub struct Agent {
    pub name: String,
    pub class: String,
    pub version: String,
    pub location: String,
    pub configuration: AgentConfig,
}

#[derive(Debug, Deserialize)]
pub struct AgentConfig {
    pub loss_factor: String,
    pub profit_factor: String,
}
