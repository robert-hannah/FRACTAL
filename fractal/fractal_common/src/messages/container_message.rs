// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use hyperion_framework::containerisation::traits::HyperionContainerDirectiveMessage;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::messages::container_directive::ContainerDirective;

use serde::{Deserialize, Serialize};

// Local
use crate::messages::{
    price::Price,
    market_data_context::MarketDataContext,
    proposed_trade::ProposedTrade,
    validated_trade::ValidatedTrade,
    account_data_context::AccountDataContext,
    trade_overview_context::TradeOverviewContext,
    executed_trades_update::ExecutedTradesUpdate,
    status_update::StatusUpdate
};

// This will be the message sent between containers
// Container and component directives are essential for the Hyperion Network
// The rest are FRACTAL specific

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContainerMessage {
    ContainerDirectiveMsg(ContainerDirective),
    ComponentDirectiveMsg(ComponentDirective),
    RawPriceMsg(Price),
    RawPriceBatchMsg(Vec<Price>),
    MarketDataContextMsg(MarketDataContext),
    ProposedTradeMsg(ProposedTrade),
    ValidatedTradeMsg(ValidatedTrade),
    AccountDataContextMsg(AccountDataContext),
    TradeOverviewContextMsg(TradeOverviewContext),
    ExecutedTradesUpdateMsg(ExecutedTradesUpdate),
    StatusUpdateMsg(StatusUpdate)
    // Add more messages as needed
}

impl HyperionContainerDirectiveMessage for ContainerMessage {
    // Gets ContainerDirective if is an instance
    fn get_container_directive_message(&self) -> Option<&ContainerDirective> {
        if let ContainerMessage::ContainerDirectiveMsg(directive) = self {
            Some(directive)
        } else {
            None
        }
    }
}
