# FRACTAL Bug Tracker

Bugs identified during pre-live safety review (2026-04-26).
All bugs were found by static analysis of the codebase — none have yet been investigated or confirmed at runtime.

**Severity levels:**
- `CRITICAL` — Will directly lose money or crash a process under live conditions
- `HIGH` — Wrong behaviour, data corruption, or dangerous edge cases
- `MEDIUM` — Precision, architecture, or design issues that compound over time

---

## BUG-001 — Division by zero in risk/reward ratio calculation

**Severity:** CRITICAL
**Status:** RESOLVED — `set_trade_bounds` now guards `target_entry_price <= 0.0` at entry (logs error and returns early). Also guards `risk == 0.0` after computing risk (logs error and returns early before any division). Both `stop_loss_percentage`, `take_profit_percentage`, and `risk_reward_ratio` are only written when the guards pass.
**File:** `fractal/fractal_common/src/messages/proposed_trade.rs`
**Line:** 73

### Description
`set_trade_bounds` computes the risk/reward ratio as:
```rust
let risk  = (self.target_entry_price - stop_loss_value).abs();
let reward = (take_profit_value - self.target_entry_price).abs();
self.risk_reward_ratio = reward / risk;
```
If `stop_loss_value == target_entry_price` then `risk = 0.0`. Rust does not panic on float division by zero — it silently produces `Inf`. If both SL and TP equal entry, `0.0 / 0.0` produces `NaN`. Either value then propagates through the entire trade lifecycle (council votes, validated trade, TradingDesk) without any downstream check catching it.

A real algorithm under market pressure could produce SL == entry through rounding or spread adjustment. The trade would be accepted with a poisoned RR ratio.

### What to investigate
- Add a guard: if `risk == 0.0`, log an error and return early (reject the trade) before the division.
- Also check: should `target_entry_price == 0.0` be guarded before the lines above it (lines 70-71 also divide by `target_entry_price`)?
- Search for any downstream consumer of `get_risk_reward_ratio()` that assumes the value is finite.

---

## BUG-002 — NaN prices silently pass the zero-value validation check

**Severity:** CRITICAL
**Status:** RESOLVED — `check_for_zero_values` renamed to `check_for_invalid_values`; all OHLC fields now checked with `> 0.0 && is_finite()`, rejecting zero, negative, NaN, and infinite values.
**File:** `fractal/data_orchestrator/src/data_processing/price_validator.rs`
**Lines:** 146–152

### Description
`check_for_zero_values` uses `!= 0.0` comparisons:
```rust
price.get(OHLC::Open) != 0.0
price.get(OHLC::Close) != 0.0
// etc.
```
In IEEE 754, `NaN != 0.0` evaluates to `true`. A NaN price from a broken exchange feed therefore passes this gate and gets stamped `is_valid = true`. It then enters price history and propagates into feature calculations, SL/TP comparisons, and PnL arithmetic — all of which produce NaN/Inf outputs silently.

Negative prices also pass (a negative close price is physically impossible but `< 0` is not checked).

### What to investigate
- Replace `!= 0.0` with `is_finite() && > 0.0` for all OHLC price fields.
- Volume/trades may legitimately be 0 — keep those checks as-is or loosen appropriately.
- Add `high >= low` while here (see BUG-008).
- Run the existing validator tests after changing — ensure no test relied on the old behaviour.

---

## BUG-003 — Sort panics on NaN, crashing the DataOrchestrator process

**Severity:** CRITICAL
**Status:** RESOLVED (DataOrchestrator) — both `.sort_by` calls in `check_for_statistical_outliers` now use `.unwrap_or(Ordering::Equal)`. NaN prices are also rejected upstream by BUG-002 fix before reaching the sort. The same pattern in `vote_mediator.rs` is tracked separately under BUG-012.
**File:** `fractal/data_orchestrator/src/data_processing/price_validator.rs`
**Lines:** 89, 100

### Description
`check_for_statistical_outliers` sorts price arrays using:
```rust
sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
```
`partial_cmp` returns `None` when either operand is `NaN`. `.unwrap()` on `None` causes a hard panic. BUG-002 allows NaN prices to reach this point, meaning a single corrupt price tick from the exchange permanently kills the DataOrchestrator process. No market data flows. All open positions continue running without SL/TP monitoring.

The same pattern exists in `vote_mediator.rs:32` — a NaN council member vote would crash the MarketExposureManager mid-trade (see BUG-012).

### What to investigate
- Replace `.unwrap()` with `.unwrap_or(std::cmp::Ordering::Equal)` as a minimum.
- Ideally, reject any price containing NaN before it reaches the sort (BUG-002 fix achieves this).
- Check: are there any other `.partial_cmp(...).unwrap()` patterns elsewhere in the codebase? Run: `grep -rn "partial_cmp.*unwrap" fractal/`

---

## BUG-004 — `accept_trade` can drive cash balance negative

**Severity:** CRITICAL
**Status:** RESOLVED — guard added at the top of `accept_trade`: if `size > self.cash_balance`, logs an error and returns early before any state mutation.
**File:** `fractal/backtest_engine/src/simulation/trading_desk.rs`
**Line:** 80

### Description
`accept_trade` deducts from `cash_balance` with no guard:
```rust
self.cash_balance -= size;
```
MEM's context (`AccountDataContext`) is always at least one full message round-trip stale by the time it's used for trade sizing. If two `ProposedTrade`s arrive at MEM in the same message burst (e.g., two tickers both signalling simultaneously), both are sized against the same stale `cash_balance`, both approved, both sent to TradingDesk, and both deducted — potentially taking `cash_balance` to a negative value. With 5x leverage, this represents real borrowed notional exposure beyond available funds.

### What to investigate
- Add a guard at the top of `accept_trade`:
  ```rust
  if size > self.cash_balance {
      log::error!("Rejecting trade {}: size {:.2} exceeds cash {:.2}", uid, size, self.cash_balance);
      return;
  }
  ```
- Consider whether the returned `ExecutedTradesUpdate` should indicate the rejection so MEM/MC are aware.
- Longer term: MEM should track in-flight approvals internally to avoid double-sizing against the same capital.

---

## BUG-005 — `margin_level` is set to 0.0 when there are no open positions

**Severity:** CRITICAL
**Status:** RESOLVED — `else` branch changed from `0.0` to `f64::MAX`. `f64::INFINITY` was tried first but serde_json serialises it as `null`, which fails to deserialise as `f64` on the receiving side. `f64::MAX` is finite, round-trips correctly, and is still larger than any conceivable margin call level.
**File:** `fractal/backtest_engine/src/simulation/trading_desk.rs`
**Line:** 189

### Description
```rust
let margin_level = if used_margin > 0.0 { equity / used_margin } else { 0.0 };
```
When no positions are open, `used_margin = 0.0`, so `margin_level = 0.0`. By broker convention, `margin_level = 0` means maximum danger (you have zero equity relative to margin). The correct value when no margin is in use is conceptually infinite — you are 100% safe.

Any future council logic that checks `margin_level < margin_call_level` to block new trades would immediately block all trading from the moment the system starts, before the first trade is ever placed.

### What to investigate
- Change the else branch: `else { f32::INFINITY }` (or a large sentinel like `f32::MAX` if the value is serialised and infinity causes issues).
- Check `AccountDataContext` serialisation — does `f32::INFINITY` round-trip correctly over Hyperion/serde?
- Check if MissionControl or the PyGame visualiser displays `margin_level` — infinity may need special-casing there.

---

## BUG-006 — `.unwrap()` on HashMap lookups will panic on missing timescale

**Severity:** CRITICAL
**Status:** RESOLVED — both `get_feature_set` and `get_price_series` now return `Option<T>` using `.cloned()`. All call sites updated: mock agents use `?` to propagate `None` from `run_strategy`; `mapping_functions.rs` loops use `let Some(...) else { continue; }` to skip missing timescales gracefully.
**Files:**
- `fractal/fractal_common/src/messages/feature_set_registry.rs` line 60
- `fractal/fractal_common/src/messages/price_series_registry.rs` line 62

### Description
```rust
// feature_set_registry.rs
pub fn get_feature_set(&self, timescale: &Timescale) -> FeatureSet {
    self.data.get(&timescale).unwrap().clone()
}

// price_series_registry.rs
pub fn get_price_series(&self, timescale: &Timescale) -> PriceSeries {
    self.data.get(&timescale).unwrap().clone()
}
```
Both methods panic if the requested timescale is not present in the map. A real algorithm requesting a timescale that was skipped (insufficient history, config mismatch, feature calculation failure) would hard-crash the SignalEngine process. Silent crash with no recovery path.

### What to investigate
- Change both return types to `Option<T>`:
  ```rust
  pub fn get_feature_set(&self, timescale: &Timescale) -> Option<FeatureSet> {
      self.data.get(timescale).cloned()
  }
  ```
- Find all call sites with `grep -rn "get_feature_set\|get_price_series" fractal/` and update them to handle `None` gracefully.
- Check: are there other `.unwrap()` calls on these registries elsewhere?

---

## BUG-007 — `trade_size_with_leverage_value` is always hardcoded to `0.0`

**Severity:** HIGH
**Status:** RESOLVED — added `set_trade_size_with_leverage_value` setter to `ValidatedTrade`; `TradingDesk.accept_trade` now calls it with `size * self.leverage` at fill time. MissionControl's CSV logger and PyGame visualiser will now show the correct notional exposure.
**File:** `fractal/market_exposure_manager/src/structs/proposed_trade_handler.rs`
**Line:** 71

### Description
`build_validated_trade` constructs a `ValidatedTrade` with the leveraged size always set to zero:
```rust
ValidatedTrade::new(
    true,
    sizing_consensus,
    0f32,           // trade_size_with_leverage_value — always wrong
    ...
```
TradingDesk currently computes `trade_size_value * self.leverage` directly for PnL, so financial calculations are not broken today. However, `get_trade_size_with_leverage_value()` is a public getter on `ValidatedTrade`. Any algorithm, reporting function, MissionControl display, or future risk check that reads this field will receive `0.0` — meaning every trade looks like it has zero notional exposure.

### What to investigate
- Establish where the leverage value should come from at the point `build_validated_trade` is called. Options:
  1. Thread leverage through from config/context into `ProposedTradeHandler`.
  2. Leave as 0 and document that the field is intentionally not populated until execution (TradingDesk sets it on accept).
- Check all usages of `get_trade_size_with_leverage_value()` in the codebase: `grep -rn "get_trade_size_with_leverage_value" fractal/`
- Check if MissionControl or the visualiser displays this field.

---

## BUG-008 — Price validation does not check that `high >= low`

**Severity:** HIGH
**Status:** RESOLVED — new `check_ohlc_geometry` method added to `PriceValidator`; validates `high >= open/close`, `low <= open/close`, and `high >= low`. Called from `validate()` before any history checks.
**File:** `fractal/data_orchestrator/src/data_processing/price_validator.rs`
**Lines:** 146–152

### Description
`check_for_zero_values` confirms all OHLC fields are non-zero but never validates the OHLC geometric relationship. A corrupt candle with `high = 48000, low = 52000` (inverted) passes validation and enters price history.

Consequence in `trading_desk.rs:resolve_trigger`:
```rust
TradeDirection::Long => {
    if low <= trade.get_stop_loss_value() { ... }      // low is abnormally high
    else if high >= trade.get_take_profit_value() { ... } // high is abnormally low
```
With inverted high/low, SL/TP triggers fire incorrectly. A long trade's SL might never trigger (because the corrupt "low" is actually high), or TP might never trigger (because the corrupt "high" is actually low). Real positions run past their exits.

### What to investigate
- Add to `check_for_zero_values`:
  ```rust
  && price.get(OHLC::High) >= price.get(OHLC::Low)
  && price.get(OHLC::High) >= price.get(OHLC::Open)
  && price.get(OHLC::High) >= price.get(OHLC::Close)
  && price.get(OHLC::Low)  <= price.get(OHLC::Open)
  && price.get(OHLC::Low)  <= price.get(OHLC::Close)
  ```
- Run through some backtest data to confirm no legitimate candles are rejected by these new constraints.

---

## BUG-009 — Off-by-one: statistical validation starts one candle too late

**Severity:** HIGH
**Status:** RESOLVED — `>` changed to `>=` in `validate()`; statistical checks now activate at exactly `min_history_size` past prices.
**File:** `fractal/data_orchestrator/src/data_processing/price_validator.rs`
**Line:** 51

### Description
```rust
if filtered_past_prices.len() > self.min_history_size {
```
`>` should be `>=`. With `min_history_size = 5`, statistical checks only activate when you have 6 or more past prices, not 5. The first price after you cross the threshold is validated with exactly the minimum required history — which is the intended behaviour, but the fencepost is one step late. One extra unvalidated candle can enter the system on startup.

### What to investigate
- Change `>` to `>=` on line 51.
- Check existing tests in `test/data_processing/test_data_validator.rs` — are any tests checking behaviour at exactly `min_history_size`? Update them if so.
- Confirm what value `min_history_size` is set to in `data_orchestrator/config/configuration.xml`.

---

## BUG-010 — Oldest candle is never validity-checked in `is_valid_history`

**Severity:** HIGH
**Status:** RESOLVED — `validate_full_history` now explicitly checks `all_price_data[len-1].is_valid()` after the main loop, which previously only covered indices `[0..len-2]` via `[i-1]`.
**File:** `fractal/data_orchestrator/src/data_processing/price_history.rs`
**Line:** 117

### Description
```rust
for i in 1..self.all_price_data.len() {
    if !self.all_price_data[i - 1].is_valid() {  // checks indices [0]..[len-2]
```
The loop runs from `i=1` to `i=len-1` and checks `[i-1]`, covering indices 0 through `len-2`. The oldest candle at index `len-1` is never checked for `is_valid`. An invalid candle sitting at the oldest position would not prevent `is_valid_history()` from returning `true`, and that candle would then be included in feature calculations.

### What to investigate
- Fix the loop to also check the last element:
  ```rust
  for i in 0..self.all_price_data.len() {
      if !self.all_price_data[i].is_valid() { ... }
  }
  ```
  (The continuity check at lines 105–113 can remain on `i-1` vs `i` since it compares adjacent pairs.)
- Consider whether this can realistically happen at steady state (only on startup when history is being filled).

---

## BUG-011 — Misleading variable shadow in `get_time_since_trade_close_ms`

**Severity:** MEDIUM
**Status:** RESOLVED — shadow variable renamed from `time_of_execution_ms` to `time_of_close_ms`. No functional change.
**File:** `fractal/fractal_common/src/messages/validated_trade.rs`
**Line:** 155

### Description
```rust
pub fn get_time_since_trade_close_ms(&self) -> Option<u64> {
    if let Some(time_of_execution_ms) = self.time_of_close_ms {  // ← named wrong
        Some(get_current_epoch_time_ms() - time_of_execution_ms)
    } else {
        None
    }
}
```
The shadow variable is named `time_of_execution_ms` but it binds `self.time_of_close_ms`. Functionally the return value is correct today (it subtracts close time). However any developer touching this code to add a comparison between execution and close time (e.g., "how long was the trade open?") would almost certainly introduce a real bug because the name implies execution time.

Compare with the correct pattern directly above it at line 147:
```rust
if let Some(time_of_execution_ms) = self.time_of_execution_ms {
```

### What to investigate
- Rename the shadow variable:
  ```rust
  if let Some(time_of_close_ms) = self.time_of_close_ms {
      Some(get_current_epoch_time_ms() - time_of_close_ms)
  ```
- No functional change, just a rename.

---

## BUG-012 — `VoteMediator` sort also panics on NaN council votes

**Severity:** HIGH
**Status:** RESOLVED — non-finite votes filtered out before mean/median computation (treated as abstain). Sort uses `.unwrap_or(std::cmp::Ordering::Equal)` as a final safety net.
**File:** `fractal/market_exposure_manager/src/structs/vote_mediator.rs`
**Line:** 32

### Description
```rust
values.sort_by(|a, b| a.partial_cmp(b).unwrap());
```
Same pattern as BUG-003. If any council member returns a `NaN` vote value (possible if a real algorithm computes `0.0/0.0` internally), `partial_cmp` returns `None` and `.unwrap()` panics. This crashes the MarketExposureManager process mid-trade cycle.

### What to investigate
- Replace with `.unwrap_or(std::cmp::Ordering::Equal)`.
- Additionally: consider adding a guard in `build_consensus` that filters out or rejects NaN vote values before sorting:
  ```rust
  let mut values: Vec<f32> = votes.iter()
      .map(|v| v.value)
      .filter(|v| v.is_finite())
      .collect();
  ```
- Decide what the correct behaviour is when a council member returns a non-finite vote: treat as abstain (0), treat as veto, or propagate an error.

---

## BUG-013 — TradeSizingCouncil gates on median but returns mean

**Severity:** MEDIUM
**Status:** RESOLVED — gate changed to `mean_value > 0.0` to match the returned value; result capped with `.max(0.0)` to prevent a negative mean producing a negative trade size.
**File:** `fractal/market_exposure_manager/src/trade_sizing_council/trade_sizing_council.rs`
**Line:** 69

### Description
```rust
if consensus.median_value > 0.0 {
    Some(consensus.mean_value)
}
```
The accept/reject decision uses `median_value` but the returned trade size uses `mean_value`. With real council members returning varied values, these can diverge significantly:
- Median > 0 (gate passes) but mean is large due to one outlier member voting a huge size → oversized trade approved.
- Median > 0 but mean ≈ 0 due to a member returning a near-zero vote → undersized trade approved but pointless.
- Both statistics are currently equal because mock members always return 45, masking the inconsistency.

### What to investigate
- Decide on the intended consensus logic (this is currently marked `// TODO: Consensus logic`).
- At minimum, use the same statistic for both the gate and the output, or document explicitly why they differ.
- Consider capping the returned value: `Some(consensus.mean_value.max(0.0))` to prevent a negative mean from producing a negative trade size.

---

## BUG-014 — `f32` used for all monetary values

**Severity:** MEDIUM
**Status:** RESOLVED — full f32 → f64 migration across all of FRACTAL. Decision was to migrate everything (prices, indicator arrays, monetary values) rather than only monetary fields, for consistency: no mixed-type boundaries, no `as f64` casts scattered through the code, single source of truth. Build clean, all 109 tests pass. Performance impact negligible at this scale (4 tickers × 6 timescales × candle cadence — not SIMD-bound).
**Files:** All financial structs — primarily:
- `fractal/backtest_engine/src/simulation/trading_desk.rs`
- `fractal/fractal_common/src/messages/validated_trade.rs`
- `fractal/fractal_common/src/messages/account_data_context.rs`

### Description
All monetary fields (`cash_balance`, `trade_size_value`, `pnl`, `equity`, etc.) use `f32`, which provides approximately 7 significant decimal digits of precision. For a £10,000 account this is adequate. For a £1,000,000 account, values in the range £1,000,000.01 cannot be represented exactly. PnL rounding errors accumulate across thousands of trades.

For high-frequency trading with large account sizes, `f32` will systematically mis-state account value, deployed capital, and cumulative PnL.

### What to investigate
- Assess the account size this system is intended to operate at.
- If > £100k, migrate all monetary fields to `f64`.
- Alternatively, consider the `rust_decimal` crate for exact decimal arithmetic (heavier but correct for financial bookkeeping).
- Note: migrating from `f32` to `f64` is a large change touching many structs and serialisation — plan carefully.

---

## BUG-015 — No overdraft protection at the architectural level (stale context race)

**Severity:** MEDIUM
**Status:** NOTED BUT IRRELEVANT FOR NOW
**Components:** MarketExposureManager ↔ BacktestEngine/MarketProxy

### Description
MEM's `Context` holds an `AccountDataContext` snapshot that is always at least one full Hyperion message round-trip stale. The sequence of events:
1. TradingDesk closes or opens a trade and emits updated `AccountDataContext`
2. This travels: TradingDesk → MC → MEM (two hops)
3. Meanwhile, MEM may receive 1-N more `ProposedTradeMsg`s and size them against the stale balance

With multiple tickers signalling simultaneously, MEM can approve more capital than physically exists before TradingDesk's rejection (BUG-004) kicks in. The rejection at BUG-004 stops the cash going negative, but trades are wasted — proposals were generated, validated, and transmitted, only to be silently dropped.

This is distinct from BUG-004 (which is the last-resort guard). This is the upstream cause.

### What to investigate
- MEM should maintain its own running estimate of remaining capital: start from the last known `AccountDataContext.capital_available`, subtract each trade it approves in-flight, and revert if TradingDesk rejects.
- Alternatively, BacktestEngine/MarketProxy should send an acknowledgement or rejection message back to MEM after `accept_trade` so MEM can update its internal state.
- This is an architecture decision — document the intended flow before implementing.

---

## BUG-016 — No persistence of open positions; process crash = lost state

**Severity:** MEDIUM
**Status:** NOTED BUT IRRELEVANT FOR NOW
**File:** `fractal/backtest_engine/src/simulation/trading_desk.rs`
**Struct:** `TradingDesk.positions: HashMap<String, ValidatedTrade>`

### Description
All open positions are held in memory inside TradingDesk. If the MarketProxy (or BacktestEngine) process crashes or is restarted, all position state is lost. In live trading this means:
- Kraken exchange still holds the open orders
- FRACTAL has no record of them
- On restart, new positions are opened without closing the orphaned Kraken orders
- Exposure is doubled (or more, across multiple restarts)

### What to investigate
- Before going live, TradingDesk needs a persistence mechanism (e.g., write positions to a local file or SQLite on every state change, reload on startup).
- On startup, MarketProxy should reconcile local state against the Kraken open orders API before accepting any new trades.
- Decide on the recovery procedure: auto-close orphaned positions? Pause trading until human confirms?

---

## BUG-017 — UID counter resets on restart, risking HashMap key collision

**Severity:** MEDIUM
**Status:** NOTED BUT IRRELEVANT FOR NOW
**File:** `fractal/fractal_common/src/utilities/uid_generator.rs`
**Line:** 18

### Description
```rust
static COUNTER: AtomicU32 = AtomicU32::new(1);
```
The counter is process-local and resets to 1 on every restart. After a crash and restart, the first new BTCUSD Long trade will be assigned UID `BTCUSD-L-1`. If position `BTCUSD-L-1` is already in TradingDesk's `positions` HashMap (loaded from persistence, or still live from a pre-crash state), it will be silently overwritten. The original position's tracking data is lost while the Kraken order may still be live.

This becomes critical once BUG-016 (persistence) is addressed — without persistence it's moot, but fixing persistence without fixing UID collision would introduce a new danger.

### What to investigate
- Change the UID to include a timestamp component or a random suffix to ensure uniqueness across restarts:
  ```rust
  let id = format!("{}-{}-{}", ticker, direction, epoch_ms);
  ```
- Or persist the counter value and reload it on startup.
- Ensure UIDs are unique across the full lifetime of the system, not just within a single process run.
