// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;
use rayon::prelude::*;  // par_iter() import
use tokio::time::Instant;

//  Local
use crate::structs::trade_agent::TradeAgent;
use crate::structs::context::Context;
use crate::trade_agent_management::trade_agents::{
    mock_agent_one::mock_agent_one::MockAgentOne,
    mock_agent_two::mock_agent_two::MockAgentTwo
};


#[derive(Debug)]
pub struct TradeAgentManager {
    active_agents: Vec<Box<dyn TradeAgent>>,
}

impl TradeAgentManager {
    pub fn new(active_agent_names: Vec<String>) -> Self {
        // Build and collect all agents
        let available_agents: Vec<Box<dyn TradeAgent>> = vec![
            Box::new(MockAgentOne::new()), 
            Box::new(MockAgentTwo::new())
        ];

        // Filter for active agents
        let active_agents: Vec<Box<dyn TradeAgent>> = available_agents
            .into_iter()
            .filter(|agent| active_agent_names.contains(&agent.get_name().to_string()))
            .collect();

        log::debug!("{} TradeAgents are ready!\n{}",
            active_agents.len(),
            active_agents
                .iter()
                .map(|agent: &Box<dyn TradeAgent>| agent.get_name())
                .collect::<Vec<_>>()
                .join(", ")
            );
        Self {
            active_agents
        }
    }

    pub fn run_trade_agent_cycles(&self, context: &Context) -> Vec<TradeProposal> {
        let start = Instant::now();
        // This is literally peak rust, I am in awe.
        // Context is an immutable borrow, so no need to clone and unlimited copies
        // par_iter runs the loop concurrently with a super lightweight non-blocking multithread
        // framework. Function returns when all threads (agents) are complete. Easy :)
        // This will also unpack the optionals and return an empty vector if there are no trades
        let trade_proposals = self.active_agents
            .par_iter()
            .filter_map(|agent| agent.run_agent(context))
            .collect::<Vec<TradeProposal>>();

        log::debug!("TradeAgentManager successfully ran all TradeAgents in {:?}", start.elapsed());
        trade_proposals

    }
}
