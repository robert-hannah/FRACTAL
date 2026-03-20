// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::enums::component_name::ComponentName;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatusUpdate {
    from: ComponentName,
    string_map: HashMap<String, String>,
    value_map: HashMap<String, f32>
}

impl StatusUpdate {
    pub fn new(from: ComponentName) -> Self {
        Self {
            from,
            string_map: HashMap::new(),
            value_map: HashMap::new()
        }
    }

    pub fn get_from(&self) -> ComponentName {
        self.from
    }

    pub fn get_string_map(&self) -> &HashMap<String, String> {
        &self.string_map
    }

    pub fn get_value_map(&self) -> &HashMap<String, f32> {
        &self.value_map
    }

    pub fn add_string_element(&mut self, key: String, value: String) {
        self.string_map.insert(key, value);
    }

    pub fn add_value_element(&mut self, key: String, value: f32) {
        self.value_map.insert(key, value);
    }
}
