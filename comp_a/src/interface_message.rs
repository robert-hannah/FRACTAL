
// Package
use common::messages::trade::Trade;
use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum InterfaceMessage {
    Start,
    Stop,
    TradeMsg            (Trade),
}
