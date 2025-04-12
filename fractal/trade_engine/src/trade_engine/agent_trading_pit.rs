// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package

// Local
use crate::trade_engine::agent::Agent;
use crate::trade_engine::context::Context;


#[derive(Clone, Debug)]
pub struct AgentTradingPit {
    agents: Vec<Agent>
}

impl Default for AgentTradingPit {
    fn default() -> Self {
        Self {
            agents: vec![]
        }
    }
}

impl AgentTradingPit {
    // pub fn add_agent(&mut self, agent: Agent) {
    //     self.agents.push(agent);
    // }

    pub async fn run(&self, context: Context) {
        for agent in &self.agents {
            agent.run(&context).await;
        }
    }
}
