// -----------------------------------------------------------------------------------------------------------------
// FRACTAL Backtest Pipeline
// Drives the FRACTAL component stack in-process, bypassing the Hyperion networking layer.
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

// Standard
use std::sync::Arc as StdArc;
use std::sync::atomic::AtomicUsize;
use std::fs::File;
use std::collections::HashMap;
use std::io::Write;
use std::time::Instant;

// Package
use fractal_common::messages::container_message::ContainerMessage;
use fractal_common::messages::price::Price;
use hyperion_framework::containerisation::traits::Initialisable;
use hyperion_framework::messages::client_broker_message::ClientBrokerMessage;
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
use mission_control::component::Component as MissionControlComponent;
use mission_control::config::Config as MissionControlConfig;


fn load_config<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let content = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read config at {path}: {e}"));
    serde_xml_rs::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to parse config at {path}: {e}"))
}

fn load_prices(path: &str) -> Vec<Price> {
    let file = File::open(path).unwrap_or_else(|e| panic!("Failed to open price data at {path}: {e}"));
    let mut rdr = csv::ReaderBuilder::new().has_headers(true).from_reader(file);

    let headers = rdr.headers().expect("Failed to read CSV headers").clone();
    let col: HashMap<String, usize> = headers.iter().enumerate().map(|(i, h)| (h.to_string(), i)).collect();

    macro_rules! field {
        ($rec:expr, $key:expr) => {
            $rec.get(*col.get($key).unwrap_or_else(|| panic!("Missing CSV column: {}", $key)))
                .and_then(|v| v.parse().ok())
                .unwrap_or_default()
        };
    }

    rdr.records()
        .filter_map(|r| r.ok())
        .map(|rec| Price::new(
            { let ts: u64 = field!(rec, "timestamp"); ts * 1000 },  // CSV timestamps are in seconds; Price expects ms
            field!(rec, "open"),
            field!(rec, "close"),
            field!(rec, "high"),
            field!(rec, "low"),
            field!(rec, "volume"),
            field!(rec, "trades"),
        ))
        .collect()
}

fn fetch_and_clear_component_buffer_messages(
    name: &str,
    buffers: &mut HashMap<String, Vec<ContainerMessage>>
) -> Vec<ContainerMessage> {
    buffers.remove(name).unwrap_or_default()
}

fn process_output_messages(
    new_messages: Vec<ClientBrokerMessage<ContainerMessage>>,
    buffers: &mut HashMap<String, Vec<ContainerMessage>>
) {
    for msg in new_messages {
        for target_client in msg.target_clients.iter() {
            buffers.entry(target_client.to_string()).or_default().push(msg.message.clone());
        }
    }
}

// ---- CLI -----------------------------------------------------------------------------------------

/// Optional command-line overrides applied on top of the XML config files.
struct CliArgs {
    /// Overrides the trades CSV log file path in MissionControl's config.
    trades_path: Option<String>,
    /// Overrides the account CSV log file path in MissionControl's config.
    account_path: Option<String>,
    /// Overrides the status CSV log file path in MissionControl's config.
    status_path: Option<String>,
    /// Overrides the trading desk random seed in BacktestEngine's config.
    seed: Option<u64>,
}

const CLI_USAGE: &str = "\
Usage: backtest_pipeline [OPTIONS]

Options:
  --output-trades-path <FILE>   Override the trades CSV log file path (MissionControl)
  --output-account-path <FILE>  Override the account CSV log file path (MissionControl)
  --output-status-path <FILE>   Override the status CSV log file path (MissionControl)
  --seed <U64>                  Override the trading desk random seed (BacktestEngine)
  -h, --help                    Print this help and exit";

/// Parse the CSV log path overrides and `--seed`. Exits the process on a malformed argument.
fn parse_cli_args() -> CliArgs {
    let mut trades_path  = None;
    let mut account_path = None;
    let mut status_path  = None;
    let mut seed         = None;
    let mut args = std::env::args().skip(1);

    let fail = |msg: String| -> ! {
        eprintln!("Error: {msg}\n\n{CLI_USAGE}");
        std::process::exit(1);
    };

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--output-trades-path" => {
                trades_path = Some(args.next().unwrap_or_else(||
                    fail("--output-trades-path requires a file path argument".into())));
            }
            "--output-account-path" => {
                account_path = Some(args.next().unwrap_or_else(||
                    fail("--output-account-path requires a file path argument".into())));
            }
            "--output-status-path" => {
                status_path = Some(args.next().unwrap_or_else(||
                    fail("--output-status-path requires a file path argument".into())));
            }
            "--seed" => {
                let raw = args.next().unwrap_or_else(|| fail("--seed requires a numeric argument".into()));
                seed = Some(raw.parse().unwrap_or_else(|_| {
                    fail(format!("--seed value '{raw}' is not a valid unsigned integer"))
                }));
            }
            "-h" | "--help" => {
                println!("{CLI_USAGE}");
                std::process::exit(0);
            }
            other => fail(format!("unknown argument '{other}'")),
        }
    }

    CliArgs { trades_path, account_path, status_path, seed }
}

#[tokio::main]
async fn main() {
    let cli = parse_cli_args();

    let container_state = StdArc::new(AtomicUsize::new(0));
    let notify = StdArc::new(Notify::new());

    // BacktestEngine — apply the --seed override before initialising
    let mut backtest_engine_config = load_config::<BacktestEngineConfig>(
        "configuration/backtest_engine/configuration.xml",
    );
    if let Some(seed) = cli.seed {
        println!("CLI override: trading desk random seed -> {seed}");
        backtest_engine_config.component.trading_desk_params.random_seed = seed;
    }
    let mut backtest_engine = BacktestEngineComponent::initialise(
        container_state.clone(),
        notify.clone(),
        StdArc::new(backtest_engine_config),
    );

    let mut data_orchestrator = DataOrchestratorComponent::initialise(
        container_state.clone(),
        notify.clone(),
        StdArc::new(load_config::<DataOrchestratorConfig>(
            "configuration/data_orchestrator/configuration.xml",
        )),
    );

    let mut signal_engine = SignalEngineComponent::initialise(
        container_state.clone(),
        notify.clone(),
        StdArc::new(load_config::<SignalEngineConfig>(
            "configuration/signal_engine/configuration.xml",
        )),
    );

    let mut market_exposure_manager = MarketExposureManagerComponent::initialise(
        container_state.clone(),
        notify.clone(),
        StdArc::new(load_config::<MarketExposureManagerConfig>(
            "configuration/market_exposure_manager/configuration.xml",
        )),
    );

    // MissionControl — apply the per-log CSV path overrides before initialising
    let mut mission_control_config = load_config::<MissionControlConfig>(
        "configuration/mission_control/configuration.xml",
    );
    {
        let csv_logging = &mut mission_control_config.component.csv_logging;
        if let Some(path) = &cli.trades_path {
            println!("CLI override: trades CSV log path -> {path}");
            csv_logging.trades.file_path = path.clone();
        }
        if let Some(path) = &cli.account_path {
            println!("CLI override: account CSV log path -> {path}");
            csv_logging.account.file_path = path.clone();
        }
        if let Some(path) = &cli.status_path {
            println!("CLI override: status CSV log path -> {path}");
            csv_logging.status.file_path = path.clone();
        }
    }
    let mut mission_control = MissionControlComponent::initialise(
        container_state.clone(),
        notify.clone(),
        StdArc::new(mission_control_config),
    );

    let load_start = Instant::now();
    let prices = load_prices("data/BTCUSD_1_FULL.csv");
    let load_elapsed = load_start.elapsed();
    println!("Loaded {} prices in {:.2}s — starting backtest", prices.len(), load_elapsed.as_secs_f64());

    let total = prices.len();
    let report_every = (total / 20).max(1); // print at most ~20 progress updates

    let mut message_buffers: HashMap<String, Vec<ContainerMessage>> = HashMap::new();
    let mut signal_count: usize = 0;
    let mut trade_count: usize = 0;

    let backtest_start = Instant::now();
    for (tick, price) in prices.into_iter().enumerate() {
        // 1. Send a price tick to BacktestEngine — updates the trading desk, emits RawPriceMsg
        // for DataOrchestrator and account/overview/status update context for MEM and MC
        process_output_messages(
            backtest_engine.process_incoming_message(ContainerMessage::RawPriceMsg(price)).await.unwrap_or_default(),
            &mut message_buffers
        );

        // 2. Forward BacktestEngine's output to DataOrchestrator
        for msg in fetch_and_clear_component_buffer_messages("DataOrchestrator", &mut message_buffers) {
            process_output_messages(
                data_orchestrator.process_incoming_message(msg).await.unwrap_or_default(),
                &mut message_buffers
            );
        }

        // 3. Forward DataOrchestrator's output to SignalEngine
        for msg in fetch_and_clear_component_buffer_messages("SignalEngine", &mut message_buffers) {
            process_output_messages(
                signal_engine.process_incoming_message(msg).await.unwrap_or_default(),
                &mut message_buffers
            );
        }

        // 4. Forward BacktestEngine, DataOrchestrattor and SingalEngine's outputs to MarketExposureManager
        // This should be sending contexts first and raw trades last - the order the messages were made
        for msg in fetch_and_clear_component_buffer_messages("MarketExposureManager", &mut message_buffers) {
            if let ContainerMessage::ProposedTradeMsg(ref _trade) = msg {
                signal_count += 1;
            }
            process_output_messages(
                market_exposure_manager.process_incoming_message(msg).await.unwrap_or_default(),
                &mut message_buffers
            );
        }

        // 5. BacktestEngine receives any validated trades before it processes the price tick, as it would in the real system
        for msg in fetch_and_clear_component_buffer_messages("BacktestEngine", &mut message_buffers) {
            if let ContainerMessage::ValidatedTradeMsg(ref _trade) = msg {
                trade_count += 1;
            }
            process_output_messages(
                backtest_engine.process_incoming_message(msg).await.unwrap_or_default(),
                &mut message_buffers
            );
        }

        // 6. Wrap up by sending statuses and contexts to MissionControl
        for msg in fetch_and_clear_component_buffer_messages("MissionControl", &mut message_buffers) {
            process_output_messages(
                mission_control.process_incoming_message(msg).await.unwrap_or_default(),
                &mut message_buffers
            );
        }

        if tick % report_every == 0 || tick + 1 == total {
            let pct = (tick + 1) as f64 / total as f64 * 100.0;
            let elapsed = backtest_start.elapsed().as_secs_f64();
            let eta = if tick > 0 { elapsed / (tick + 1) as f64 * (total - tick - 1) as f64 } else { 0.0 };
            let filled = (pct / 100.0 * 30.0) as usize;
            print!("\r{:5.1}%  [{}{}]  elapsed {:.1}s  eta {:.1}s",
                pct, "#".repeat(filled), "-".repeat(30 - filled), elapsed, eta);
            let _ = std::io::stdout().flush();
        }
    }
    println!();

    let backtest_elapsed = backtest_start.elapsed();
    println!("Backtest complete — {} signals, {} validated trades", signal_count, trade_count);
    println!("Backtest: {:.2}s  |  Load: {:.2}s  |  Total: {:.2}s",
        backtest_elapsed.as_secs_f64(),
        load_elapsed.as_secs_f64(),
        (load_elapsed + backtest_elapsed).as_secs_f64(),
    );
}
