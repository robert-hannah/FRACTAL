// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};

// Package
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::messages::proposed_trade::ProposedTrade;
use fractal_common::enums::component_name::ComponentName;
use fractal_common::messages::status_update::StatusUpdate;
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use tokio::sync::Notify;
use tokio::sync::mpsc::{Receiver, Sender};

// Local
use crate::config::Config;
use crate::structs::context::Context;
use crate::structs::proposed_trade_handler::ProposedTradeHandler;


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    config: StdArc<Config>,
    context: Context,
    proposed_trade_handler: ProposedTradeHandler,
    total_validated: u64,
    total_rejected: u64
}

// Hyperion Network Containerisation - Initialise Component
impl Initialisable for Component {
    type ConfigType = Config;
    fn initialise(
        container_state: StdArc<AtomicUsize>,
        container_state_notify: StdArc<Notify>,
        config: StdArc<Self::ConfigType>
    ) -> Self {
        // Will panic if there's a problem, which we want seeing we do this on startup
        Component::new(container_state, container_state_notify, config)
    }
}

// Hyperion Network Containerisation - Run Component
#[async_trait]
impl Run for Component {
    type Message = ContainerMessage;
    async fn run(
        mut self,
        mut comp_in_rx: Receiver<Self::Message>,
        comp_out_tx: Sender<ClientBrokerMessage<Self::Message>>
    ) {
        log::info!("{} has started successfully", self.config.container.name);
        loop {
            if self.component_state == ComponentState::Dead {
                break;
            }
            tokio::select! {
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container.name, message);
                    if let Some(results) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container.name);
                        let to_location = format!("{} Container", self.config.container.name);
                        for result in results.iter() {
                            add_to_tx_with_retry(&comp_out_tx, &result, &from_location, &to_location).await;
                        }
                    }
                }
                _ = self.container_state_notify.notified() => {
                    // Check if container is shutting down
                    if self.container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
                        self.component_state = ComponentState::Dormant;
                        break;
                    }
                }
            }
        }
        log::info!("{} task has closed", self.config.container.name);
    }
}

impl Component {
    fn new(
        container_state: StdArc<AtomicUsize>,
        container_state_notify: StdArc<Notify>,
        config: StdArc<Config>
    ) -> Self {
        Self {
            container_state,
            container_state_notify,
            component_state: ComponentState::Active,
            config: config.clone(),
            context: Context::new(config.component.max_context_timestamp_spread_ms),
            proposed_trade_handler: ProposedTradeHandler::new(config.component.councils.clone(), config.component.parallelise_council_members.clone()),
            total_validated: 0,
            total_rejected: 0,
        }
    }

    pub async fn process_incoming_message(
        &mut self,
        message: ContainerMessage,
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
        match message {
            ContainerMessage::ComponentDirectiveMsg(comp_directive) => {
                log::trace!(
                    "{} is processing a component directive: {:?}",
                    self.config.container.name,
                    comp_directive
                );
                match comp_directive {
                    ComponentDirective::SetToActive => {
                        self.component_state = ComponentState::Active;
                        log::info!("{} is now active", self.config.container.name);
                    }
                    ComponentDirective::SetToDormant => {
                        self.component_state = ComponentState::Dormant;
                        log::info!("{} is now dormant", self.config.container.name);
                    }
                    ComponentDirective::WriteToFile => {
                        // Handle writing to file if needed
                        log::debug!(
                            "{} received a write to file directive, no file writing configured.",
                            self.config.container.name
                        );
                    }
                }
            }

            ContainerMessage::MarketDataContextMsg(market_data_context) => {
                self.context.set_market_data_context(market_data_context);
            }
            ContainerMessage::AccountDataContextMsg(account_data_context) => {
                self.context.set_account_data(account_data_context);
            }
            ContainerMessage::TradeOverviewContextMsg(trade_overview_context) => {
                self.context.set_trade_overview(trade_overview_context);
            }
            ContainerMessage::ProposedTradeMsg(proposed_trade) => {
                return self.run_proposed_trade_handler_cycle(&proposed_trade);
            }

            // Component specific message handlers go here!
            _ => {
                if self.component_state == ComponentState::Active {
                    log::debug!(
                        "{} has received an unmapped message: {:?}",
                        self.config.container.name,
                        message
                    );
                }
            }
        }
        // Do nothing
        None
    }

    fn run_proposed_trade_handler_cycle(
        &mut self,
        proposed_trade: &ProposedTrade
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {

        let (validated_trade, cycle_time) = self.proposed_trade_handler.run_cycle(
            &self.context, proposed_trade
        );

        let trade_validated = validated_trade.is_some();
        if trade_validated {
            self.total_validated += 1;
        } else {
            self.total_rejected += 1;
        }

        let mut messages = vec![];
        if let Some(vt) = validated_trade {
            messages.push(ClientBrokerMessage::new(
                vec!["MissionControl", "BacktestEngine"],
                ContainerMessage::ValidatedTradeMsg(vt)
            ));
        }

        let mut status = StatusUpdate::new(ComponentName::MarketExposureManager);
        status.add_value_element("cycle_time_ms".to_string(),    cycle_time.as_secs_f64() * 1000.0);
        status.add_value_element("trade_validated".to_string(),  trade_validated as u8 as f64);
        status.add_value_element("total_validated".to_string(),  self.total_validated as f64);
        status.add_value_element("total_rejected".to_string(),   self.total_rejected as f64);

        messages.push(ClientBrokerMessage::new(
            vec!["MissionControl"], ContainerMessage::StatusUpdateMsg(status)
        ));

        Some(messages)
    }
}
