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
use crate::SERIES_LENGTH;
use crate::enums::timescale::Timescale;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeatureSet {
    timescale: Timescale,
    feature_map: HashMap<String, HashMap<String, [f64; SERIES_LENGTH]>>, // FeatureName -> FeatureElements
}

impl Default for FeatureSet {
    fn default() -> Self {
        Self {
            timescale: Timescale::H4,
            feature_map: HashMap::new(),
        }
    }
}

impl FeatureSet {
    pub fn new(timescale: Timescale) -> Self {
        Self {
            timescale,
            feature_map: HashMap::new(),
        }
    }

    pub fn add_feature(
        &mut self,
        feature_name: String,
        feature_elements: HashMap<String, [f64; SERIES_LENGTH]>,
    ) {
        self.feature_map.insert(feature_name, feature_elements);
    }
    pub fn get_feature(
        &self,
        feature_name: &str,
    ) -> Option<&HashMap<String, [f64; SERIES_LENGTH]>> {
        self.feature_map.get(feature_name)
    }

    pub fn get_all_features(
        &self
    ) -> HashMap<String, HashMap<String, [f64; SERIES_LENGTH]>> {
        self.feature_map.clone()
    }
}
