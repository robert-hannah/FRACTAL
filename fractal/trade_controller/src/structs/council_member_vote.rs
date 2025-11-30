// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package

//  Local


pub struct CouncilMemberVote {
    pub value: f32,
    pub pass: bool,
    pub reasoning: String
}

impl CouncilMemberVote {
    pub fn new(value: f32, pass: bool, reasoning: String) -> Self {
        Self {
            value, pass, reasoning
        }
    }
}
