// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;

// Package

// Local
use crate::trade_engine::agent::Agent;
use crate::trade_engine::context::Context;
use crate::config::Config;


#[derive(Clone, Debug)]
pub struct AgentTradingPit {
    agents: Vec<Agent>
}

impl AgentTradingPit {
    pub fn new(config: StdArc<Config>) -> Self {
        let agents = config.component.agents.agent_vec
        .iter()
        .inspect(|agent| log::debug!("AgentTradingPit created agent {}, v{}", agent.name, agent.version))
        .map(Agent::new)
        .collect();

        AgentTradingPit { agents }
    }

    pub async fn run(&self, context: Context) {
        for agent in &self.agents {
            agent.run(&context).await;
        }
    }
}
