// -----------------------------------------------------------------------------------------------------------------
// FRACTAL Backtest Pipeline
// Drives the FRACTAL component stack in-process, bypassing the Hyperion networking layer.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

// Package
use hyperion_framework::containerisation::traits::Initialisable;
use tokio::sync::Notify;

// Components
use backtest_engine::component::Component as BacktestEngineComponent;
use backtest_engine::config::Config as BacktestEngineConfig;
use data_orchestrator::component::Component as DataOrchestratorComponent;
use data_orchestrator::config::Config as DataOrchestratorConfig;
use signal_engine::component::Component as SignalEngineComponent;
use signal_engine::config::Config as SignalEngineConfig;
use market_exposure_manager::component::Component as MarketExposureManagerComponent;
use market_exposure_manager::config::Config as MarketExposureManagerConfig;


fn load_config<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let content = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read config at {path}: {e}"));
    serde_xml_rs::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to parse config at {path}: {e}"))
}

#[tokio::main]
async fn main() {
    let container_state = Arc::new(AtomicUsize::new(0));
    let notify = Arc::new(Notify::new());

    let _backtest_engine = BacktestEngineComponent::initialise(
        container_state.clone(),
        notify.clone(),
        Arc::new(load_config::<BacktestEngineConfig>(
            "configuration/backtest_engine/configuration.xml",
        )),
    );

    let _data_orchestrator = DataOrchestratorComponent::initialise(
        container_state.clone(),
        notify.clone(),
        Arc::new(load_config::<DataOrchestratorConfig>(
            "configuration/data_orchestrator/configuration.xml",
        )),
    );

    let _signal_engine = SignalEngineComponent::initialise(
        container_state.clone(),
        notify.clone(),
        Arc::new(load_config::<SignalEngineConfig>(
            "configuration/signal_engine/configuration.xml",
        )),
    );

    let _market_exposure_manager = MarketExposureManagerComponent::initialise(
        container_state.clone(),
        notify.clone(),
        Arc::new(load_config::<MarketExposureManagerConfig>(
            "configuration/market_exposure_manager/configuration.xml",
        )),
    );

    println!("All components initialised successfully");
}
