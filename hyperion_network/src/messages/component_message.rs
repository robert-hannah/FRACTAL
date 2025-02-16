// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};
use common::messages::price_carrier::PriceCarrier as PC;

// Local
use crate::messages::control_command::ControlCommand as CC;
use crate::messages::communication_request::CommunicationRequest as CR;
use crate::messages::component_status::ComponentStatus as CS;
use crate::messages::component_heartbeat::ComponentHeartbeat as CH;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ComponentMessage {
    ControlCommandMsg           (CC),
    CommunicationRequestMsg     (CR),
    ComponentStatusMsg          (CS),
    HeartbeatMsg                (CH),
    PriceCarrierMsg             (PC)
}
