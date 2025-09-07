// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;
use std::fmt::Debug;

// Package
use fractal_common::enums::timescale::Timescale;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::component::SERIES_LENGTH;

// Traits
pub trait Feature: Debug + 'static + Send + Sync {
    fn get_name(&self) -> String;
    fn get_timescale(&self) -> Timescale;
    fn get_feature_map(&self) -> HashMap<String, [f32; SERIES_LENGTH]>; // Returns all named elements of the feature for a SERIES_LENGTH (e.g. 32 candles)
    fn calculate(&mut self, prices: &[f32; MAX_CANDLE_HISTORY]) -> Result<(), String>; // This array will be the full price data set (e.g. 250 candles)
}
