// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::enums::feature_type::FeatureType;

// Local
use crate::component::SERIES_LENGTH;


// Traits
pub trait Feature {
    fn calculate(&mut self, prices: &[f32]) -> Result<(), String>;          // This array will be the full price data set (e.g. 250 candles)
    fn get_feature_type(&self) -> &FeatureType;
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]>;     // Returns all named elements of the feature for a SERIES_LENGTH (e.g. 32 candles)
}
