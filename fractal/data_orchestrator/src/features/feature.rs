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
use std::fmt::Debug;
use std::collections::HashMap;

// Package
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::component::SERIES_LENGTH;

// Traits
pub trait Feature: Debug + 'static + Send + Sync {
    fn get_name(&self) -> String;
    fn get_timescale(&self) -> Timescale;
    fn get_feature_map(&self) -> HashMap<String, [f64; SERIES_LENGTH]>; // Returns all named elements of the feature for a SERIES_LENGTH (e.g. 32 candles)
    fn calculate(&mut self, prices: &[Price; MAX_CANDLE_HISTORY]) -> Result<(), String>; // Full OHLC candle history (e.g. 250 candles); newest at index 0. Indicators extract the fields they need (close, high, low, ...).
}
