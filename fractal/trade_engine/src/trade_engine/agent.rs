// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package

// Local
use crate::trade_engine::context::Context;
use crate::config::Agent as ConfigAgent;


#[derive(Clone, Debug)]
pub struct Agent {
    pub name: String,
    // pub class: String,
    // pub version: String,
    // pub location: String
}


impl Agent {
    pub fn new(config: &ConfigAgent) -> Self {
        Self {
            name: config.name.clone(),
            // class: config.class,
            // version: config.version,
            // location: config.location
        }
    }

    pub async fn run(&self, _context: &Context) {
        log::debug!("{:?} is running", self.name);
        // log::debug!("Prices: {:?}", context.get_latest_prices().get_ticker());
        // log::debug!("Features: {:?}", context.get_latest_features().get_ticker());
    }
}
