// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package

// Local
use crate::trade_engine::context::Context;


#[derive(Clone, Debug)]
pub struct Agent {
    pub name: String
}


impl Agent {
    // pub fn new() -> Self {
    //     Self {
    //         name: "Agent_1".to_string()
    //     }
    // }

    pub async fn run(&self, context: &Context) {
        log::debug!("{:?} is running", self.name);
        log::debug!("Prices: {:?}", context.get_latest_prices().ticker);
        log::debug!("Features: {:?}", context.get_latest_features().ticker);
    }
}
