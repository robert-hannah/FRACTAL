// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::{AtomicUsize, Ordering};

// Package
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::traits::trade::Trade;
use fractal_common::utilities::time_utilities::get_current_epoch_time_ms;
use hyperion_framework::containerisation::component_state::ComponentState;
use hyperion_framework::containerisation::container_state::ContainerState;
use hyperion_framework::containerisation::traits::{Initialisable, Run};
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::utilities::tx_sender::add_to_tx_with_retry;

use async_trait::async_trait;
use rand::random_range;
use tokio::time::{sleep, Duration};
use tokio::sync::{mpsc, Notify};
use tokio::sync::mpsc::{Receiver, Sender};
use fractal_common::messages::{
    price::Price,
    account_data_context::AccountDataContext,
    trade_overview_context::TradeOverviewContext
};

// Local
use crate::config::Config;
use crate::interfaces::csv_reader::CSVReader;


#[derive(Debug)]
pub struct Component {
    container_state: StdArc<AtomicUsize>,
    container_state_notify: StdArc<Notify>,
    component_state: ComponentState,
    config: StdArc<Config>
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

        // Start data feed thread
        let (price_data_tx, mut price_data_rx) = mpsc::channel::<Price>(64);
        self.start_data_feed_thread(price_data_tx, &comp_out_tx).await;

        // Start account data update thread
        let (account_data_tx, mut account_data_rx) = mpsc::channel::<AccountDataContext>(64);
        self.start_account_data_update_thread(account_data_tx);

        // Start trade overview update thread
        let (trade_overview_data_tx, mut trade_overview_data_rx) = mpsc::channel::<TradeOverviewContext>(64);
        self.start_trade_overview_update_thread(trade_overview_data_tx);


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
                        let to_location = format!("{} Container", self.config.container.name);
                        for result in results.iter() {
                            add_to_tx_with_retry(
                                &comp_out_tx, &result, &from_location, &to_location
                            ).await;
                        }
                    }
                }

                // Send price data straight to DataOrchestrator, don't even touch component
                Some(message) = price_data_rx.recv() => {
                    log::trace!("{} Price message from data feed: {:?}", self.config.container.name, message);
                    let from_location = format!("{} main loop", self.config.container.name);
                    let to_location = format!("{} Container", self.config.container.name);
                    let client_broker_message = ClientBrokerMessage::new(
                        vec!["DataOrchestrator"],
                        ContainerMessage::RawPriceMsg(message)
                    );
                    log::debug!(
                        "Sending Price message to DataOrchestrator. Timestamp: {}",
                        message.get_timestamp_ms()
                    );
                    add_to_tx_with_retry(
                        &comp_out_tx, &client_broker_message, &from_location, &to_location
                    ).await;
                }

                // Send account data straight to MarketExposureManager and MissionControl
                Some(message) = account_data_rx.recv() => {
                    log::trace!("{} AccountDataUpdate message received", self.config.container.name);
                    let from_location = format!("{} main loop", self.config.container.name);
                    let to_location = format!("{} Container", self.config.container.name);
                    let client_broker_message = ClientBrokerMessage::new(
                        vec!["MarketExposureManager", "MissionControl"],
                        ContainerMessage::AccountDataContextMsg(message)
                    );
                    add_to_tx_with_retry(
                        &comp_out_tx, &client_broker_message, &from_location, &to_location
                    ).await;
                }

                // Send trade overview data straight to MarketExposureManager and MissionControl
                Some(message) = trade_overview_data_rx.recv() => {
                    log::trace!("{} AccountDataUpdate message received", self.config.container.name);
                    let from_location = format!("{} main loop", self.config.container.name);
                    let to_location = format!("{} Container", self.config.container.name);
                    let client_broker_message = ClientBrokerMessage::new(
                        vec!["MarketExposureManager", "MissionControl"],
                        ContainerMessage::TradeOverviewContextMsg(message)
                    );
                    add_to_tx_with_retry(
                        &comp_out_tx, &client_broker_message, &from_location, &to_location
                    ).await;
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
            config
        }
    }

    async fn process_incoming_message(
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

            ContainerMessage::ValidatedTradeMsg(validated_trade) => {
                log::info!(
                    "{} received ValidatedTrade ({}) at {}",
                    self.config.container.name,
                    validated_trade.get_uid(),
                    get_current_epoch_time_ms()
                );
            }

            // Component-specific message handlers go here!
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

    async fn start_data_feed_thread(
        &self,
        price_data_tx: Sender<Price>,
        comp_out_tx: &Sender<ClientBrokerMessage<ContainerMessage>>
    ) {
        // Build CSV reader
        log::info!("{} is starting CSV reader", self.config.container.name);
        let csv_reader = CSVReader::new(
            self.container_state.clone(),
            self.config.component.csv_reader_params.clone(),
            price_data_tx
        );

        // Retrieve batch prices for startup
        let price_batch_for_startup: Vec<Price> = csv_reader.get_initial_price_batch();

        // Send the batch to DataOrchestrator
        let from_location = format!("{} main loop", self.config.container.name);
        let to_location = format!("{} Container", self.config.container.name);
        let client_broker_message = ClientBrokerMessage::new(
            vec!["DataOrchestrator"], ContainerMessage::RawPriceBatchMsg(price_batch_for_startup)
        );
        add_to_tx_with_retry(
            comp_out_tx, &client_broker_message, &from_location, &to_location
        ).await;

        // Now start the CSV reader loop in a new task
        tokio::spawn(async move {
            csv_reader.start_interface_loop().await;
        });
    }

    fn start_account_data_update_thread(&self, account_data_tx: Sender<AccountDataContext>) {
        let container_name = self.config.container.name.clone();
        let container_state = self.container_state.clone();

        tokio::spawn(async move {
            let mut total_account_value = 100_000f32;
            let mut capital_deployed = 10_000f32;
            let mut unrealised_pnl = 25.243f32;
            let mut margin_call_level = 0.5f32;
            let current_leverage = 4.5f32;
            let margin_rate = 0.02f32;

            loop {
                // Sleep for random 5–12 seconds whilst checking for shutdown every second
                let delay_count = random_range(3..=8);
                for _ in 0..delay_count {
                    sleep(Duration::from_secs(1)).await;
                    if container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
                        log::info!("{}: account data update thread shutting down", container_name);
                        return;
                    }
                }

                total_account_value *= 1.01f32;
                capital_deployed *= 1.01f32;
                unrealised_pnl *= 1.01f32;
                margin_call_level *= 1.05f32;

                let equity = total_account_value - unrealised_pnl;

                // Generate dummy account data
                let update = AccountDataContext::new(
                    total_account_value,
                    capital_deployed,
                    current_leverage,
                    capital_deployed * current_leverage,
                    equity,
                    margin_rate,
                    unrealised_pnl,
                    capital_deployed * current_leverage * margin_rate,
                    equity / (capital_deployed * current_leverage * margin_rate),
                    margin_call_level
                );

                add_to_tx_with_retry(
                    &account_data_tx,
                    &update,
                    &format!("{} account data update loop", container_name),
                    &format!("{} Container", container_name)
                ).await;

                log::debug!("Sending AccountDataUpdate to MissionControl & MarketExposureManager");
            }
        });
    }

    fn start_trade_overview_update_thread(&self, trade_data_tx: Sender<TradeOverviewContext>) {
        let container_name = self.config.container.name.clone();
        let container_state = self.container_state.clone();

        tokio::spawn(async move {
            let mut value_in_active_trades = 1_000f32;
            let active_trade_count = 4u16;
            let mut value_in_pending_trades = 300f32;
            let pending_trade_count = 1u16;
            let long_trades_active_or_pending_count = 2u16;
            let short_trades_active_or_pending_count = 1u16;

            loop {
                // Sleep for random 5–12 seconds whilst checking for shutdown every second
                let delay_count = random_range(3..=8);
                for _ in 0..delay_count {
                    sleep(Duration::from_secs(1)).await;
                    if container_state.load(Ordering::SeqCst) == ContainerState::ShuttingDown as usize {
                        log::info!("{}: trade overview update thread shutting down", container_name);
                        return;
                    }
                }

                value_in_active_trades *= 1.01f32;
                value_in_pending_trades *= 1.01f32;

                // Generate dummy account data
                let update = TradeOverviewContext::new(
                    value_in_active_trades,
                    active_trade_count,
                    value_in_pending_trades,
                    pending_trade_count,
                    long_trades_active_or_pending_count,
                    short_trades_active_or_pending_count
                );

                add_to_tx_with_retry(
                    &trade_data_tx,
                    &update,
                    &format!("{} trade overview update loop", container_name),
                    &format!("{} Container", container_name)
                ).await;

                log::debug!("Sending TradeOverviewUpdate to MissionControl & MarketExposureManager");
            }
        });

    }
}
