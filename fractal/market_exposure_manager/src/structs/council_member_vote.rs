// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package

// Local


pub struct CouncilMemberVote {
    pub value: f32,
    pub pass: bool,
}

impl CouncilMemberVote {
    pub fn new(value: f32, pass: bool) -> Self {
        Self {
            value, pass
        }
    }
}
