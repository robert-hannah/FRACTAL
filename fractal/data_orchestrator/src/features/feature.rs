// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fmt::Debug;
use std::collections::HashMap;

// Package
use fractal_common::enums::timescale::Timescale;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::component::SERIES_LENGTH;

// Traits
pub trait Feature: Debug + 'static + Send + Sync {
    fn get_name(&self) -> String;
    fn get_timescale(&self) -> Timescale;
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]>; // Returns all named elements of the feature for a SERIES_LENGTH (e.g. 32 candles)
    fn calculate(&mut self, prices: &[f64; MAX_CANDLE_HISTORY]) -> Result<(), String>; // This array will be the full price data set (e.g. 250 candles)
}
