

// Package
use serde::{Deserialize, Serialize};
use crate::messages::container_directive::ContainerDirective as CD;


// This will be the message that is sent between containers
// Container directive is essential for hyperion to work
// The rest are FRACTAL specific


#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ContainerMessage {
    ContainerDirectiveMsg       (CD)
}
