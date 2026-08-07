# FRACTAL Backtest Pipeline

A single-process harness that drives the full FRACTAL component stack against historical
price data, bypassing the Hyperion TCP networking layer entirely.

Where the normal backtest runs each component as its own OS process talking over TCP
(see `fractal/build_run_all_linux_backtest.sh`), this crate links the same components
together in-process and calls them directly. Same pipeline, same trade agents, no
sockets and no terminal windows — which makes it the right tool for parameter sweeps
and for running many backtests unattended.

## Layout

```
backtest_pipeline/
  src/main.rs        <- Wires the component stack together and runs the simulation
  configuration/     <- Per-component XML config, one directory per component
  data/              <- Historical price CSVs (not committed — see below)
  build_release.sh   <- Builds a self-contained release bundle
```

## Historical data is not in the repository

`.gitignore` excludes `**/*.csv`, so `data/` ships empty apart from `.gitkeep`. A fresh
clone will build and run, but the pipeline has no prices to read until you supply them.

Place one CSV per instrument in `data/`, named after the ticker and timescale it holds —
the checked-in configuration expects `data/BTCUSD_1_FULL.csv`, one-minute BTCUSD candles.
The reader (`fractal/backtest_engine/src/interfaces/csv_reader.rs`) is the authority on
the exact column format.

## Build and run

Requires a Rust toolchain and **Python 3.12** — `mission_control` links against the
PyGame visualiser through PyO3, so the interpreter must be present at build time.

```bash
cd backtest_pipeline
PYO3_PYTHON=python3.12 cargo build --release
./target/release/backtest_pipeline
```

Component behaviour is driven by the XML files under `configuration/`, which mirror the
per-component `config/` directories in the main `fractal/` workspace.

## Release bundles

```bash
./build_release.sh
```

Builds in release mode and assembles a runnable bundle — binary, `configuration/`, and
`data/` — under `../releases/FRACTAL_BacktestRelease_001_<date>/`. The script fails fast
if `python3.12` is not on `PATH`. Note that `releases/` is gitignored.
