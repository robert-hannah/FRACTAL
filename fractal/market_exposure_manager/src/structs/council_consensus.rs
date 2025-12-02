// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package

// Local


pub struct CouncilConsensus {
    pub mean_value: f32,
    pub median_value: f32,
    pub votes_for: usize,
    pub votes_against: usize
}

impl CouncilConsensus {
    pub fn new(
        mean_value: f32, 
        median_value: f32, 
        votes_for: usize, 
        votes_against:usize
    ) -> Self {
        Self {
            mean_value, median_value, votes_for, votes_against
        }
    }
}
