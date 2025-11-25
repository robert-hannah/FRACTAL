// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;

//  Local
use crate::structs::{
    trade_agent::TradeAgent,
    context::Context,
    trade_bound_strategy::TradeBoundStrategy,
    trade_signal_strategy::TradeSignalStrategy
};
use crate::trade_agent_management::trade_agents::mock_agent_one::{
    mock_bound_strategy::MockBoundStrategy,
    mock_signal_strategy::MockSignalStrategy
};


#[derive(Debug)]
pub struct MockAgentOne {
    name: &'static str,
    trade_signal_strategy: Box<dyn TradeSignalStrategy>,
    trade_bound_strategy: Box<dyn TradeBoundStrategy>
}

impl MockAgentOne {
    pub fn new() -> Self {
        Self {
            name: "MockAgentOne",
            trade_signal_strategy: Box::new(MockSignalStrategy::new()),
            trade_bound_strategy: Box::new(MockBoundStrategy::new())
        }
    }
}

impl TradeAgent for MockAgentOne {
    fn run_agent(&self, context: &Context) -> Option<TradeProposal> {
        if let Some(mut trade_proposal) = self.trade_signal_strategy.run_strategy(context) {
            self.trade_bound_strategy.run_strategy(context, &mut trade_proposal);
            Some(trade_proposal)
        } else {
            None
        }
    }

    fn get_name(&self) -> &str {
        self.name
    }
}
