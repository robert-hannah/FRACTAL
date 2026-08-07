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
use std::collections::HashMap;

// Package
use hyperion_framework::containerisation::traits::{ContainerIdentidy, HeartbeatConfigProvider, LogLevel};
use hyperion_framework::heartbeat::config::{HeartbeatConfig, HeartbeatXml};
use serde::Deserialize;

// Local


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
#[derive(Debug, Deserialize)]
pub struct Component {
    pub parallelise_agents: bool,
    #[serde(rename = "active_agents")]
    pub active_agents: ActiveAgents,
}

#[derive(Debug, Deserialize)]
pub struct ActiveAgents {
    #[serde(rename = "agent")]
    pub agents: Vec<String>,
}
