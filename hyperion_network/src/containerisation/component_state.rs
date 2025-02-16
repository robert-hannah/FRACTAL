// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------


#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComponentState {
    Running = 0,
    ShuttingDown = 1,
    Closed = 2
}

impl From<usize> for ComponentState {
    fn from(value: usize) -> Self {
        match value {
            0 => ComponentState::Running,
            1 => ComponentState::ShuttingDown,
            2 => ComponentState::Closed,
            _ => panic!("Invalid component state value"),
        }
    }
}
