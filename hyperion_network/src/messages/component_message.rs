// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::topics::control_command::ControlCommand as CC;
use crate::topics::communication_request::CommunicationRequest as CR;
use crate::topics::component_status::ComponentStatus as CS;
use crate::topics::component_heartbeat::ComponentHeartbeat as CH;
use crate::topics::price_carrier::PriceCarrier as PC;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ComponentMessage {
    ControlCommandMsg           (CC),
    CommunicationRequestMsg     (CR),
    ComponentStatusMsg          (CS),
    HeartbeatMsg                (CH),
    PriceCarrierMsg             (PC)
}
