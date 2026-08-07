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

// Package

// Local


#[allow(dead_code)]
pub struct CouncilConsensus {
    pub mean_value: f64,
    pub median_value: f64,
    pub votes_for: usize,
    pub votes_against: usize
}

impl CouncilConsensus {
    pub fn new(
        mean_value: f64, 
        median_value: f64, 
        votes_for: usize, 
        votes_against:usize
    ) -> Self {
        Self {
            mean_value, median_value, votes_for, votes_against
        }
    }
}
