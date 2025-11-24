// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::trade_proposal::TradeProposal;
use rayon::prelude::*;  // par_iter() import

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

// For now, just going to run agents in series but in future there'll be opportunity to run each agent
// on its own thread and use tx/rx to send data and trade proposals to and from the TradeAgentManager.
// Just keeping it simple until threading is really necessary.
impl TradeAgentManager {
    pub fn new() -> Self {
        // TODO: Find active agents from config
        let active_agents: Vec<Box<dyn TradeAgent>> = vec![
            Box::new(MockAgentOne::new()), 
            Box::new(MockAgentTwo::new())
        ];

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
        // This is literally peak rust, I am in awe.
        // Context is an immutable borrow, so no need to clone it
        // par_iter runs the loop concurrently with a super lightweight multithread framework, easy :)
        self.active_agents
            .par_iter()
            .filter_map(|agent| agent.run_agent(context))
            .collect::<Vec<TradeProposal>>()
    }
}
