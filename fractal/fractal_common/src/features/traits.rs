// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Local
use crate::enums::feature_type::FeatureType;
use crate::SERIES_LENGTH;


// Traits
pub trait Feature {
    // fn new() -> Self;
    fn calculate(&mut self, prices: &[f32; SERIES_LENGTH]);
    fn get_feature_type(&self) -> &FeatureType;
    fn get_feature(&self) -> &[f32; SERIES_LENGTH];
}
