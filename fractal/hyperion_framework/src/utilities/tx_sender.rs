// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use tokio::sync::mpsc;
use tokio::time::{sleep, Duration};


pub async fn add_to_tx_with_retry<T>(tx: &mpsc::Sender<T>, message: &T, from_location: &str, to_location: &str)
where 
    T: Clone + Send + Sync
{
    let mut attempts = 0;
    let max_attempts = 5;

    loop {
        match tx.try_send(message.clone()) {
            Ok(_) => {
                // log::debug!("Message forwarded to main successfully.");
                break;
            }
            Err(mpsc::error::TrySendError::Full(_)) => {
                attempts += 1;
                if attempts >= max_attempts {
                    log::error!("Failed to add message to TX channel from {} to {} after {} attempts", from_location, to_location, max_attempts);
                    break;
                }
                // Exponential backoff before retrying
                sleep(Duration::from_millis(100 * 2u64.pow(attempts))).await;
            }
            Err(mpsc::error::TrySendError::Closed(_)) => {
                log::error!("TX channel is closed. Cannot send message from {} to {}", from_location, to_location);
                break;
            }
        }
    }
}
