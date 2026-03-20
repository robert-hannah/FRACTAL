// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::proposed_trade::ProposedTrade;

// Local
use crate::structs::{
    trade_agent::TradeAgent,
    context::Context,
    trade_bound_strategy::TradeBoundStrategy,
    trade_signal_strategy::TradeSignalStrategy
};
use crate::trade_agent_management::trade_agents::mock_agent_two::{
    mock_bound_strategy::MockBoundStrategy,
    mock_signal_strategy::MockSignalStrategy
};


#[derive(Debug)]
pub struct MockAgentTwo {
    name: &'static str,
    trade_signal_strategy: Box<dyn TradeSignalStrategy>,
    trade_bound_strategy: Box<dyn TradeBoundStrategy>
}

impl MockAgentTwo {
    pub fn new() -> Self {
        Self {
            name: "MockAgentTwo",
            trade_signal_strategy: Box::new(MockSignalStrategy::new()),
            trade_bound_strategy: Box::new(MockBoundStrategy::new())
        }
    }
}

impl TradeAgent for MockAgentTwo {
    fn run_agent(&self, context: &Context) -> Option<ProposedTrade> {
        if let Some(mut proposed_trade) = self.trade_signal_strategy.run_strategy(context) {
            self.trade_bound_strategy.run_strategy(context, &mut proposed_trade);
            Some(proposed_trade)
        } else {
            None
        }
    }

    fn get_name(&self) -> &str {
        self.name
    }
}
