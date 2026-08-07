# FRACTAL

**Framework for Real-time Autonomous Crypto Trading and Adaptive Learning**

FRACTAL is a modular, distributed trading framework written in Rust. It is designed to be a
research and experimentation platform today, and a production-capable foundation tomorrow:
the scaffolding, message contracts, and component lifecycle are intentionally built so that
real trading algorithms can be plugged in later and run against a live exchange with minimal
rewiring.

> ⚠️ **FRACTAL does not ship with any real trading algorithms.** Every `TradeAgent` and
> `CouncilMember` in this repository is a placeholder (`MockAgentOne`, `MockMemberOne`,
> etc.) that exists purely to exercise the pipeline. The point of this codebase is the
> *framework* — strategies are deliberately out-of-scope and must be supplied by the user.

---

## What is FRACTAL?

At a high level, FRACTAL is a pipeline of independent processes that together form a
complete trading system:

1. **Ingest** market data (live from an exchange, or historical from CSV for backtesting).
2. **Process** raw prices into validated candle history and technical features (SMA, EMA,
   MACD, RSI, …) across multiple timescales.
3. **Generate** trade proposals by running any number of pluggable `TradeAgent` strategies
   in parallel against the current market context.
4. **Vet** each proposal through two voting councils — one decides *whether* to take the
   trade, the other decides *how big* the position should be.
5. **Execute** validated trades on the exchange (currently stubbed) and feed account /
   exposure state back into the pipeline.
6. **Observe** everything from a central `MissionControl` process that aggregates metrics
   and drives a live visualiser.

Each stage is its own OS process, communicating over TCP via structured messages. This gives
clean separation of concerns, lets components be restarted independently, and makes it easy
to swap real implementations in for the mock ones without touching the rest of the system.

### Why does it exist?

- **A testbed for algorithm design.** The framework handles all the plumbing — data
  validation, feature computation, message routing, parallel execution, position sizing
  arbitration, account-state tracking — so that experimentation can focus on the
  `TradeAgent` and `CouncilMember` traits.
- **A foundation that scales toward production.** The component boundaries, async
  networking, and message contracts are designed so that the same agents which run inside
  the backtest can later run live against a real exchange (e.g. Kraken) with only the
  `MarketProxy` swapped out.
- **A real exercise in distributed Rust.** Built on top of the
  [hyperion-framework](https://crates.io/crates/hyperion-framework) (a sibling project by
  the same author) for component lifecycle and TCP messaging, and on Tokio + Rayon for
  per-component async and parallelism.

### Current state *(as of 2026-08-07)*

- Full framework scaffolding is complete and all components build & communicate.
- `BacktestEngine` reads historical CSV data and drives the pipeline end-to-end.
- `MissionControl` runs a primitive PyGame visualiser.
- No real trading algorithms are implemented — all agents and council members are mocks.
- No live exchange connection — `MarketProxy` is a stub awaiting integration.

---

## How it works (high level)

```
BacktestEngine (or MarketProxy in production)
    │  RawPriceMsg / RawPriceBatchMsg
    ▼
DataOrchestrator           (validate, build history, compute features)
    │  MarketDataContextMsg
    ▼
  ┌─────────────────────────────────┐
  ▼                                 ▼
SignalEngine                  MissionControl   (also receives every other message type)
    │  ProposedTradeMsg
    ▼
MarketExposureManager        (validation council + sizing council)
    │  ValidatedTradeMsg
    ▼
MarketProxy                  (executes on exchange — future work)
    │  AccountDataContextMsg + TradeOverviewContextMsg
    ▼
MissionControl / MarketExposureManager   (context updates)
```

Each arrow is a typed message in the `ContainerMessage` enum, serialised across a TCP
connection managed by hyperion-framework.

### Where the "modularity" lives

Two traits define every extension point a strategy author needs:

- **`TradeAgent`** — `run_agent(&MarketDataContext) -> Option<ProposedTrade>`. Implement
  this and drop your agent into the `SignalEngine`'s registry; it will be executed in
  parallel with every other registered agent on each tick.
- **`CouncilMember`** — `request_vote(&context, &proposed_trade) -> CouncilMemberVote`.
  Implement this on either the validation or sizing council to influence whether and how
  trades get taken. Votes are aggregated by a `VoteMediator` into a `CouncilConsensus`.

Real strategies, real risk models, and real sizing logic all live behind these two traits.
Adding them does not require touching any other component.

---

## Related projects

FRACTAL is the central application, but it sits alongside two companion projects:

### hyperion-framework
**Repo:** [github.com/robert-hannah/hyperion-framework](https://github.com/robert-hannah/hyperion-framework) ·
[crates.io](https://crates.io/crates/hyperion-framework) ·
[docs](https://docs.rs/hyperion-framework)

A lightweight component-based TCP framework, also written by the author of FRACTAL.
It provides the underlying machinery that every FRACTAL component is built on:
`HyperionContainer` lifecycle, async TCP messaging, per-component CLI control,
configuration & network-topology parsing, structured logging, and heartbeat monitoring.
FRACTAL is essentially a domain-specific application of hyperion.

### fractal_visual_tools
**Repo:** [github.com/robert-hannah/fractal_visual_tools](https://github.com/robert-hannah/fractal_visual_tools)

A Python/PyGame toolkit used by `MissionControl` (via PyO3) to render the live system
view — price charts, runtime metrics, component status, trade overview, etc. Kept in a
separate project so the visualiser can evolve independently of the Rust core and the
Python venv stays out of the trading code's build path.

---

## Repository layout

```
FRACTAL/
  fractal/                            <- Rust workspace root
    Cargo.toml                        <- Workspace manifest (edition 2024)
    backtest_engine/
    data_orchestrator/
    fractal_common/                   <- Shared types/traits library
    market_exposure_manager/
    market_proxy/
    mission_control/
    signal_engine/
    sub/                              <- Git submodules (hyperion-framework, visual tools)
    build_run_all_linux_backtest.sh   <- Build all crates, open each in its own terminal
    build_run_all_linux_backtest_primative.sh
  backtest_pipeline/                  <- Historical CSV data + tooling for backtests
  documentation/
  LICENSE                             <- Apache License, Version 2.0
  NOTICE
  README.md
```

---

## Components

### MarketProxy
**Crate:** `market_proxy`
**Role:** Exchange interface. Executes validated trades, receives live price data and
account data. Currently minimal — placeholder for future exchange (e.g. Kraken) integration.
**Key files:** `src/main.rs`, `src/component.rs`, `src/config.rs`

### DataOrchestrator
**Crate:** `data_orchestrator`
**Role:** Data processing pipeline. Receives raw prices, validates them, maintains price
history (up to 250 candles per timescale), computes technical indicators (SMA, EMA, MACD,
RSI), and publishes `MarketDataContextMsg` downstream.
**Key files:** `src/component.rs`, `src/data_processing/`, `src/features/`
**Config:** `config/configuration.xml` (active tickers, timescales, feature parameters,
validation thresholds)

| Setting | Value |
|---|---|
| Active tickers | BTCUSD, ETHUSD, LTCUSD, XRPUSD |
| Timescales | M1, M5, M15, M30, H1, H4 |
| Max candle history | 250 candles per timescale |
| Series sent downstream | 32 candles (`SERIES_LENGTH` constant) |

### SignalEngine *(called SignalGenerator in design docs)*
**Crate:** `signal_engine`
**Role:** Runs `TradeAgent`s in parallel (Rayon `par_iter`) against `MarketDataContext` to
produce `ProposedTrade`s with entry price, stop loss, take profit, and risk/reward ratio.
**Key files:** `src/component.rs`, `src/trade_agent_management/`, `src/structs/`
**Trade agents:** `MockAgentOne`, `MockAgentTwo` *(placeholders — real strategies must be added by the user)*
**Trait:** `TradeAgent { run_agent(&context) -> Option<ProposedTrade> }`
**Output:** `ProposedTradeMsg`

### MarketExposureManager
**Crate:** `market_exposure_manager`
**Role:** Takes a `ProposedTrade` and runs it through two councils:
1. `TradeValidationCouncil` — votes approve/reject on the trade
2. `TradeSizingCouncil` — votes on position size / capital allocation

Uses a Council pattern: each council has members that each cast a `CouncilMemberVote`;
`VoteMediator` aggregates into `CouncilConsensus` (`votes_for` vs `votes_against`).
**Key files:** `src/component.rs`, `src/trade_validation_council/`, `src/trade_sizing_council/`
**Council members:** `MockMemberOne`, `MockMemberTwo` *(placeholders — real logic must be added by the user)*
**Trait:** `CouncilMember { request_vote(&context, &proposed_trade) -> CouncilMemberVote }`
**Context holds:** `MarketDataContext` + `AccountDataContext` + `TradeOverviewContext`
**Output:** `ValidatedTradeMsg`

### MissionControl
**Crate:** `mission_control`
**Role:** System overseer — receives all message types, tracks runtime metrics, and drives
the PyGame visualiser from `fractal_visual_tools`.
**Key files:** `src/component.rs`, `src/structs/runtime_metrics.rs`, `src/visuals/real_time_visualiser.rs`
**Visualiser:** Python/PyGame via PyO3 (toggle with `run_visualiser` flag in config)

**Runtime metrics tracked:**
- `total_runtime_realised_pnl`
- `best_trade_pnl` / `worst_trade_pnl`
- `closed_trade_count`
- `won_trades` / `win_rate`

### BacktestEngine
**Crate:** `backtest_engine`
**Role:** Replaces `MarketProxy` in backtest mode. Reads historical price CSVs and feeds
synthetic `RawPriceMsg`, `AccountDataContextMsg`, and `TradeOverviewContextMsg` into the
pipeline.
**Key files:** `src/component.rs`, `src/interfaces/csv_reader.rs`

---

## Shared library: `fractal_common`

`fractal_common` (v0.2.0) is depended on by every component and defines the wire-level
contracts. If you are writing a new agent or council member, this is where the types you
need to know about live.

### Enums

| Enum | Values |
|---|---|
| `ComponentName` | BacktestEngine, DataOrchestrator, SignalEngine, MarketExposureManager, MissionControl, MarketProxy |
| `Ticker` | BTCUSD, ETHUSD, LTCUSD, XRPUSD |
| `Timescale` | M1(60s), M5(300s), M15(900s), M30(1800s), H1(3600s), H4(14400s) |
| `TradeDirection` | Hold, Long, Short |
| `TradeState` | Pending, Open, Closed, Abandoned |
| `FeatureType` | SMA, EMA, MACD, RSI |
| `OHLC` | Open, Close, High, Low, Volume |

### ContainerMessage *(top-level message enum over the wire)*

```
ContainerDirectiveMsg(ContainerDirective)   <- Shutdown, SystemShutdown, RetryAllConnections
ComponentDirectiveMsg(ComponentDirective)   <- SetToActive, SetToDormant, WriteToFile
RawPriceMsg(Price)
RawPriceBatchMsg(Vec<Price>)
MarketDataContextMsg(MarketDataContext)
ProposedTradeMsg(ProposedTrade)
ValidatedTradeMsg(ValidatedTrade)
AccountDataContextMsg(AccountDataContext)
TradeOverviewContextMsg(TradeOverviewContext)
StatusUpdateMsg(StatusUpdate)
```

### Key structs

**`Price`**
Fields: `timestamp_ms`, `open`, `close`, `high`, `low`, `volume`, `trades`, `is_valid`
Methods: `get(OHLC)`, `set(OHLC)`, `round_down_timestamp()`

**`PriceSeries`** *(array of exactly `SERIES_LENGTH=32` Price objects, stack-allocated)*
Fields: `prices: [Price; 32]`, `timescale`, `newest_timestamp_ms`, `oldest_timestamp_ms`

**`PriceSeriesRegistry`**
Fields: `HashMap<Timescale, PriceSeries>`, `is_valid`, `timestamp_ms`
*(one registry per ticker; sent inside `MarketDataContext`)*

**`FeatureSet`**
Fields: `HashMap<FeatureName, HashMap<ElementName, [f64; 32]>>`
e.g. `"MACD"` → `{"macd_line": [...], "signal_line": [...], "histogram": [...]}`

**`FeatureSetRegistry`**
Fields: `HashMap<Timescale, FeatureSet>`

**`MarketDataContext`**
Fields: `timestamp_ms`, `price_series_registry: PriceSeriesRegistry`, `feature_set_registry: FeatureSetRegistry`
Broadcast to: SignalEngine, MarketExposureManager, MissionControl

**`ProposedTrade`**
Fields: `uid (UID)`, `time_of_candle_ms`, `time_of_signal_ms`, `ticker`, `trade_direction`,
`target_entry_price`, `stop_loss_value`, `stop_loss_percentage`,
`take_profit_value`, `take_profit_percentage`, `risk_reward_ratio`, `signal_agent_name`

**`ValidatedTrade`** *(extends ProposedTrade)*
Adds: `is_valid`, `trade_size_value`, `trade_size_with_leverage_value`,
`time_of_validation_ms`, `trade_state`, `trade_result_value`, `trade_result_percentage`

**`AccountDataContext`**
Fields: `total_account_value`, `account_value_available`, `capital_deployed`, `current_leverage`,
`full_notional_exposure`, `equity`, `margin_rate`, `unrealised_pnl`, `used_margin`,
`margin_level`, `margin_call_level`

**`TradeOverviewContext`**
Fields: `value_in_active_trades`, `active_trade_count`,
`value_in_pending_trades`, `pending_trade_count`,
`long_trades_active_or_pending_count`, `short_trades_active_or_pending_count`

**`UID`** *(trade unique identifier)*
Format: `"BTCUSD-L-0001"` (ticker - direction initial - counter)

### Traits

**`Trade`** *(common interface for `ProposedTrade` and `ValidatedTrade`)*
`get_uid()`, `get_ticker()`, `get_trade_direction()`, `get_target_entry_price()`,
`get_stop_loss_value()`, `get_take_profit_value()`, `get_risk_reward_ratio()`,
`get_signal_agent_name()`, `get_time_of_candle_ms()`

### Constants

| Constant | Value | Description |
|---|---|---|
| `SERIES_LENGTH` | 32 | Candles per `PriceSeries` sent downstream |
| `MAX_CANDLE_HISTORY` | 250 | Candles kept in DataOrchestrator history per timescale |

---

## Networking

**Transport:** [hyperion-framework](https://crates.io/crates/hyperion-framework) (custom
async TCP messaging layer) + Tokio MPSC channels internally.
Each component runs as a separate OS process.
Network addresses defined in each component's `config/network_topology.xml`.

| Component | Address |
|---|---|
| MissionControl | 127.0.0.1:50500 |
| MarketProxy | 127.0.0.1:50501 |
| DataOrchestrator | 127.0.0.1:50502 |
| SignalEngine | 127.0.0.1:50503 |
| MarketExposureManager | 127.0.0.1:50504 |

---

## Concurrency model

| Layer | Mechanism |
|---|---|
| Each component | Single Tokio async runtime |
| SignalEngine agents | Rayon `par_iter` (parallel across `TradeAgent`s) |
| MarketExposureManager council votes | Rayon `par_iter` (parallel across `CouncilMember`s) |
| Context structs | Passed as immutable borrows → safe concurrent read access |
| All messages | `serde` Serialize/Deserialize (JSON optional for registry logging) |

---

## Build & run

All components built with: `cargo build --release -p <crate_name>`
The backtest launch script compiles all packages and opens each component in a separate
terminal window.

**Requires:** cargo, Python (for PyO3 / visualiser), wmctrl (Linux window management).

**Component directive states:**

| Directive | Behaviour |
|---|---|
| `SetToActive` | Component processes incoming messages |
| `SetToDormant` | Component ignores messages |
| `WriteToFile` | Component writes current state to disk |

---

## License

FRACTAL is licensed under the **Apache License, Version 2.0**. See [`LICENSE`](LICENSE)
for the full text and [`NOTICE`](NOTICE) for attribution requirements.

```
Copyright 2026 Robert Hannah

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```

Contributions submitted for inclusion in this work are licensed under the same terms,
per section 5 of the License.

### Disclaimer

FRACTAL is research and experimentation software. It is **not financial advice**, and it
carries no warranty of fitness for live trading. Automated trading can lose money rapidly.
Using this software to trade real capital is done entirely at your own risk — see sections
7 and 8 of the License.
