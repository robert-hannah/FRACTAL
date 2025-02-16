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
use crate::containerisation::component_state::ComponentState;

use tokio::time::{sleep, Duration};
use tokio::sync::Notify;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::signal;


// Function to handle shutdown signals and console commands
pub async fn listen_for_component_shutdown(component_state: StdArc<AtomicUsize>, component_state_notify: StdArc<Notify>) {

    // Create an async task for handling OS signals
    let shutdown_signal = signal::ctrl_c();
    // Create an async task for reading console input
    let mut stdin = BufReader::new(tokio::io::stdin()).lines();

    tokio::select! {
        _ = shutdown_signal => {
            log::info!("Shutdown signal received (Ctrl+C).");
        }
        Ok(Some(line)) = stdin.next_line() => {
            if line.trim().eq_ignore_ascii_case("s") {
                log::info!("Shutdown command received via console.");
            }
        }
    }

    component_state.store(ComponentState::ShuttingDown as usize, Ordering::SeqCst);
    component_state_notify.notify_one(); // Notify threads that comp state has changed
    sleep(Duration::from_secs(5)).await;
    component_state.store(ComponentState::Closed as usize, Ordering::SeqCst);
}
