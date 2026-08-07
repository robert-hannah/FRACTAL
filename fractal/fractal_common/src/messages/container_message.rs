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

// Package
use hyperion_framework::containerisation::traits::{HyperionContainerDirectiveMessage, HyperionHeartbeatMessage};
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::messages::container_directive::ContainerDirective;
use hyperion_framework::messages::heartbeat::{HeartbeatRequest, HeartbeatResponse};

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
    fn get_container_directive_message(&self) -> Option<&ContainerDirective> {
        if let ContainerMessage::ContainerDirectiveMsg(directive) = self {
            Some(directive)
        } else {
            None
        }
    }
}

impl HyperionHeartbeatMessage for ContainerMessage {
    fn as_heartbeat_request(&self) -> Option<HeartbeatRequest> {
        if let ContainerMessage::ContainerDirectiveMsg(ContainerDirective::HeartbeatRequest {
            request_id, sender_name, timestamp_ms
        }) = self {
            Some(HeartbeatRequest {
                request_id: *request_id,
                sender_name: sender_name.clone(),
                timestamp_ms: *timestamp_ms,
                component_alive: true,          // enriched by container before forwarding
                ms_since_last_activity: 0,
                container_state_val: 0,
            })
        } else {
            None
        }
    }

    fn as_heartbeat_response(&self) -> Option<HeartbeatResponse> {
        if let ContainerMessage::ContainerDirectiveMsg(ContainerDirective::HeartbeatResponse {
            request_id, responder_name, timestamp_ms, component_alive,
            ms_since_last_activity, container_state_val
        }) = self {
            Some(HeartbeatResponse {
                request_id: *request_id,
                responder_name: responder_name.clone(),
                timestamp_ms: *timestamp_ms,
                component_alive: *component_alive,
                ms_since_last_activity: *ms_since_last_activity,
                container_state_val: *container_state_val,
            })
        } else {
            None
        }
    }

    fn make_heartbeat_request(request_id: u64, sender_name: String, timestamp_ms: u64) -> Option<Self> {
        Some(
            ContainerMessage::ContainerDirectiveMsg(ContainerDirective::HeartbeatRequest {
                request_id, sender_name, timestamp_ms
            }
        ))
    }

    fn make_heartbeat_response(
        request_id: u64,
        timestamp_ms: u64,
        component_alive: bool,
        ms_since_last_activity: u64,
        container_state_val: usize,
    ) -> Option<Self> {
        Some(ContainerMessage::ContainerDirectiveMsg(
            ContainerDirective::HeartbeatResponse {
                request_id,
                responder_name: String::new(), // filled by the container's name via sender_name lookup
                timestamp_ms,
                component_alive,
                ms_since_last_activity,
                container_state_val,
            }
        ))
    }
}
