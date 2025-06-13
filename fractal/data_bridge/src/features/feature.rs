// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Debug;
use std::collections::HashMap;

// Package
use fractal_common::enums::feature_type::FeatureType;
use fractal_common::enums::timescale::Timescale;

// Local
use crate::component::SERIES_LENGTH;
use crate::component::MAX_CANDLE_HISTORY;


// Traits
pub trait Feature {
    fn calculate(&mut self, prices: &[f32; MAX_CANDLE_HISTORY]) -> Result<(), String>;          // This array will be the full price data set (e.g. 250 candles)
    fn get_feature_type(&self) -> &FeatureType;
    fn get_name(&self) -> String;      
    fn get_timescale(&self) -> Timescale;                                   
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]>;     // Returns all named elements of the feature for a SERIES_LENGTH (e.g. 32 candles)
}


// Object-safe clone for trait objects
pub trait FeatureClone: Feature + Send + Sync + Debug {
    fn clone_box(&self) -> Box<dyn FeatureClone>;
}

impl<T> FeatureClone for T
where
    T: Feature + Clone + Send + Sync + Debug + 'static,
{
    fn clone_box(&self) -> Box<dyn FeatureClone> {
        Box::new(self.clone())
    }
}

impl Clone for Box<dyn FeatureClone> {
    fn clone(&self) -> Box<dyn FeatureClone> {
        self.clone_box()
    }
}
