// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;

//  Local
use crate::structs::trade_agent::TradeAgent;


#[derive(Debug)]
pub struct MockAgentOne {
    name: String
}

impl MockAgentOne {
    pub fn new() -> Self {
        Self {
            name: "MockAgentOne".to_string()
        }
    }
}

impl TradeAgent for MockAgentOne {
    fn run_agent(&self) -> Option<TradeProposal> {
        None
    }

    fn get_name(&self) -> String {
        self.name.clone()
    }
}
