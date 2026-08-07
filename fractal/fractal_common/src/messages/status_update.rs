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
use serde::{Deserialize, Serialize};

// Local
use crate::enums::component_name::ComponentName;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatusUpdate {
    from: ComponentName,
    string_map: HashMap<String, String>,
    value_map: HashMap<String, f64>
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

    pub fn get_value_map(&self) -> &HashMap<String, f64> {
        &self.value_map
    }

    pub fn add_string_element(&mut self, key: String, value: String) {
        self.string_map.insert(key, value);
    }

    pub fn add_value_element(&mut self, key: String, value: f64) {
        self.value_map.insert(key, value);
    }
}
