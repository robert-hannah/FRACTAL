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
use fractal_common::enums::component_name::ComponentName;
use fractal_common::enums::ticker::Ticker;
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::messages::price::Price;
use fractal_common::messages::status_update::StatusUpdate;
use fractal_common::traits::trade::Trade;
use fractal_common::utilities::time_utilities::get_current_epoch_time_ms;
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use tokio::sync::{mpsc, Notify};
use tokio::sync::mpsc::{Receiver, Sender};

// Local
use crate::config::Config;
use crate::interfaces::csv_reader::CSVReader;
use crate::simulation::trading_desk::TradingDesk;


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    config: StdArc<Config>,
    trading_desk: TradingDesk,
    active_ticker: Ticker,
    prices_processed: u64,
}

// Hyperion Network Containerisation - Initialise Component
impl Initialisable for Component {
    type ConfigType = Config;
    fn initialise(
        container_state: StdArc<AtomicUsize>,
        container_state_notify: StdArc<Notify>,
        config: StdArc<Self::ConfigType>
    ) -> Self {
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

        // Start price data feed thread
        let (price_data_tx, mut price_data_rx) = mpsc::channel::<Price>(64);
        self.start_data_feed_thread(price_data_tx, &comp_out_tx).await;

        // Main loop
        loop {
            if self.component_state == ComponentState::Dead {
                break;
            }
            tokio::select! {
                Some(message) = comp_in_rx.recv() => {
                    log::trace!("{} received message: {:?}", self.config.container.name, message);
                    if let Some(results) = self.process_incoming_message(message).await {
                        let from_location = format!("{} main loop", self.config.container.name);
                        let to_location   = format!("{} Container",  self.config.container.name);
                        for result in results.iter() {
                            add_to_tx_with_retry(
                                &comp_out_tx, &result, &from_location, &to_location
                            ).await;
                        }
                    }
                }

                // Forward price to DataOrchestrator, then update the desk and broadcast contexts
                Some(price) = price_data_rx.recv() => {
                    self.prices_processed += 1;

                    log::trace!(
                        "{} price from data feed: timestamp={}",
                        self.config.container.name, price.get_timestamp_ms()
                    );

                    let from_location = format!("{} main loop", self.config.container.name);
                    let to_location   = format!("{} Container", self.config.container.name);

                    // Send raw price to DataOrchestrator
                    add_to_tx_with_retry(
                        &comp_out_tx,
                        &ClientBrokerMessage::new(
                            vec!["DataOrchestrator"],
                            ContainerMessage::RawPriceMsg(price)
                        ),
                        &from_location, &to_location
                    ).await;

                    // Update the desk and gather resulting contexts
                    let (account_ctx, trade_overview_ctx, executed_trades_update) =
                        self.trading_desk.process_price_update(&price, self.active_ticker);

                    let open_positions   = executed_trades_update.get_live_trades().len();
                    let closed_this_tick = executed_trades_update.get_recently_closed_trades().len();

                    add_to_tx_with_retry(
                        &comp_out_tx,
                        &ClientBrokerMessage::new(
                            vec!["MarketExposureManager", "MissionControl"],
                            ContainerMessage::AccountDataContextMsg(account_ctx)
                        ),
                        &from_location, &to_location
                    ).await;

                    add_to_tx_with_retry(
                        &comp_out_tx,
                        &ClientBrokerMessage::new(
                            vec!["MarketExposureManager", "MissionControl"],
                            ContainerMessage::TradeOverviewContextMsg(trade_overview_ctx)
                        ),
                        &from_location, &to_location
                    ).await;

                    add_to_tx_with_retry(
                        &comp_out_tx,
                        &ClientBrokerMessage::new(
                            vec!["MissionControl"],
                            ContainerMessage::ExecutedTradesUpdateMsg(executed_trades_update)
                        ),
                        &from_location, &to_location
                    ).await;

                    let mut status = StatusUpdate::new(ComponentName::BacktestEngine);
                    status.add_value_element("prices_processed".to_string(), self.prices_processed as f64);
                    status.add_value_element("open_positions".to_string(),   open_positions as f64);
                    status.add_value_element("closed_this_tick".to_string(), closed_this_tick as f64);
                    add_to_tx_with_retry(
                        &comp_out_tx,
                        &ClientBrokerMessage::new(
                            vec!["MissionControl"],
                            ContainerMessage::StatusUpdateMsg(status)
                        ),
                        &from_location, &to_location
                    ).await;
                }

                _ = self.container_state_notify.notified() => {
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
        let desk_params = &config.component.trading_desk_params;
        let active_ticker = Ticker::from_string(&desk_params.active_ticker)
            .unwrap_or_else(|| panic!(
                "BacktestEngine: unknown active_ticker '{}' in config",
                desk_params.active_ticker
            ));
        let trading_desk = TradingDesk::new(
            desk_params.starting_capital,
            desk_params.leverage,
            desk_params.margin_rate,
            desk_params.margin_call_level,
            desk_params.random_seed,
        );
        Self {
            container_state,
            container_state_notify,
            component_state: ComponentState::Active,
            config,
            trading_desk,
            active_ticker,
            prices_processed: 0,
        }
    }

    pub async fn process_incoming_message(
        &mut self,
        message: ContainerMessage,
    ) -> Option<Vec<ClientBrokerMessage<ContainerMessage>>> {
        match message {
            ContainerMessage::ComponentDirectiveMsg(comp_directive) => {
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
                        log::debug!(
                            "{} received WriteToFile directive — no file writing configured.",
                            self.config.container.name
                        );
                    }
                }
            }

            ContainerMessage::ValidatedTradeMsg(validated_trade) => {
                log::info!(
                    "{} received ValidatedTrade ({}) at {}",
                    self.config.container.name,
                    validated_trade.get_uid(),
                    get_current_epoch_time_ms()
                );
                self.trading_desk.accept_trade(validated_trade);
            }

            // For backtest_pipeline
            ContainerMessage::RawPriceMsg(price) => {
                self.prices_processed += 1;

                // Update the desk and gather resulting contexts
                let (account_ctx, trade_overview_ctx, executed_trades_update) =
                    self.trading_desk.process_price_update(&price, self.active_ticker);

                let open_positions   = executed_trades_update.get_live_trades().len();
                let closed_this_tick = executed_trades_update.get_recently_closed_trades().len();

                let mut status = StatusUpdate::new(ComponentName::BacktestEngine);
                status.add_value_element("prices_processed".to_string(), self.prices_processed as f64);
                status.add_value_element("open_positions".to_string(),   open_positions as f64);
                status.add_value_element("closed_this_tick".to_string(), closed_this_tick as f64);

                return Some(vec![
                    ClientBrokerMessage::new(
                        vec!["MarketExposureManager", "MissionControl"],
                        ContainerMessage::StatusUpdateMsg(status)
                    ),
                    ClientBrokerMessage::new(
                        vec!["MarketExposureManager", "MissionControl"],
                        ContainerMessage::AccountDataContextMsg(account_ctx)
                    ),
                    ClientBrokerMessage::new(
                        vec!["MissionControl"],
                        ContainerMessage::TradeOverviewContextMsg(trade_overview_ctx)
                    ),
                    // MissionControl needs the trade update to log trade events — mirrors the live run() loop.
                    ClientBrokerMessage::new(
                        vec!["MissionControl"],
                        ContainerMessage::ExecutedTradesUpdateMsg(executed_trades_update)
                    ),
                    ClientBrokerMessage::new(
                        vec!["DataOrchestrator"],
                        ContainerMessage::RawPriceMsg(price)
                    )
                ]);
            }

            _ => {
                if self.component_state == ComponentState::Active {
                    log::debug!(
                        "{} received unmapped message: {:?}",
                        self.config.container.name,
                        message
                    );
                }
            }
        }
        None
    }

    async fn start_data_feed_thread(
        &self,
        price_data_tx: Sender<Price>,
        comp_out_tx: &Sender<ClientBrokerMessage<ContainerMessage>>
    ) {
        log::info!("{} is starting CSV reader", self.config.container.name);

        let csv_reader = CSVReader::new(
            self.container_state.clone(),
            self.config.component.csv_reader_params.clone(),
            price_data_tx
        );

        // Send the initial price batch to DataOrchestrator
        let price_batch = csv_reader.get_initial_price_batch();
        let from_location = format!("{} main loop", self.config.container.name);
        let to_location   = format!("{} Container",  self.config.container.name);
        add_to_tx_with_retry(
            comp_out_tx,
            &ClientBrokerMessage::new(
                vec!["DataOrchestrator"],
                ContainerMessage::RawPriceBatchMsg(price_batch)
            ),
            &from_location, &to_location
        ).await;

        tokio::spawn(async move {
            csv_reader.start_interface_loop().await;
        });
    }
}
