// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc as StdArc;

// Package
use tokio::time::{sleep, Duration};
use tokio::sync::mpsc;

// Local
use crate::containerisation::component_state::ComponentState;
use crate::topics::component_message::ComponentMessage;
use crate::topics::component_heartbeat::ComponentHeartbeat;
use crate::utilities::time_utils::get_current_epoch_time;



pub async fn run_component_heartbeat(component_status: StdArc<AtomicUsize>, client_tx: mpsc::Sender<ComponentMessage>, component_name: &str) {
    loop {
        if ComponentState::from(component_status.load(Ordering::SeqCst)) != ComponentState::Running {
            break;
        }

        match client_tx.try_send(ComponentMessage::HeartbeatMsg(ComponentHeartbeat::create_heartbeat(component_name.to_string()))) {
            Ok(_) => log::info!("{} Heartbeat at {}", component_name.to_string(), get_current_epoch_time()),
            Err(mpsc::error::TrySendError::Full(_)) => {
                log::warn!("{} channel buffer is full. Could not send ComponentHeartbeat", component_name.to_string());
                // TODO: Handle the full buffer case (e.g., wait, retry, etc.)
            },
            Err(mpsc::error::TrySendError::Closed(_)) => {
                log::warn!("{} channel is closed. Could not send ComponentHeartbeat", component_name.to_string());
                break;
            }
        }
        sleep(Duration::from_secs(5)).await; // Sleep periodically for heartbeat
    }
}
