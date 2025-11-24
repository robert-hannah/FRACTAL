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
use crate::structs::context::Context;
use crate::trade_agent_management::trade_agents::mock_agent_two::{
    mock_bound_strategy,
    mock_signal_strategy
};


#[derive(Debug)]
pub struct MockAgentTwo {
    name: &'static str
}

impl MockAgentTwo {
    pub fn new() -> Self {
        Self {
            name: "MockAgentTwo"
        }
    }
}

impl TradeAgent for MockAgentTwo {
    fn run_agent(&self, context: &Context) -> Option<TradeProposal> {
        None
    }

    fn get_name(&self) -> &str {
        self.name
    }
}
