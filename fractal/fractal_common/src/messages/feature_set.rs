// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::messages::feature_type::FeatureType;
use crate::messages::feature::Feature;
use crate::messages::timescale::Timescale;

// Consts
const FEATURE_COUNT: usize = FeatureType::COUNT;


#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct FeatureSet {
    pub timescale:  Timescale,
    pub features:   [Feature; FEATURE_COUNT]
}

impl Default for FeatureSet {
    fn default() -> Self {
        // Generate an array of Feature
        let features: [Feature; FEATURE_COUNT] = [Feature::default(); FEATURE_COUNT];
        Self {
            timescale: Timescale::M1,
            features
        }
    }
}
