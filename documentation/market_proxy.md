# MarketProxy

The exchange-facing component of FRACTAL. In production this is the only
component that talks to the outside world: forwarding price ticks in, executing
validated trades out, and reporting account state back into the system.

**Status: stub.** Currently a placeholder that handles container directives but
performs no exchange interaction. The real implementation (Kraken first) lives
behind this same shape — the surrounding components are already wired up to
talk to it as if it were live.

---

## Intended Inputs / Outputs

| Direction | Message                       | From / To                  |
|-----------|-------------------------------|----------------------------|
| In        | `ValidatedTradeMsg`           | MarketExposureManager      |
| Out       | `RawPriceMsg`                 | DataOrchestrator           |
| Out       | `AccountDataContextMsg`       | MarketExposureManager, MissionControl |
| Out       | `TradeOverviewContextMsg`     | MarketExposureManager, MissionControl |
| Out       | `ExecutedTradesUpdateMsg`     | MissionControl             |

In production, this is exactly the contract `BacktestEngine` fulfils today.
The two are interchangeable from every other component's point of view.

---

## Role

Three jobs, in order of urgency for live operation:

1. **Price ingress.** Subscribe to the exchange's tick feed, normalise into
   FRACTAL's `Price` struct, emit as `RawPriceMsg` to DataOrchestrator.
2. **Trade execution.** Receive `ValidatedTradeMsg` from MEM, place the order
   on the exchange, track its lifecycle (pending → filled → SL/TP triggered →
   closed), emit account/overview/executed-trades updates back into the system.
3. **State reconciliation.** On startup, pull the current account state and
   any orphaned open positions from the exchange and reconcile against any
   persisted local state before accepting new trades. (See BUG-016 in the
   bug tracker.)

---

## Notable Design Points

- **Same shape as BacktestEngine.** `BacktestEngine` is, deliberately, the
  reference implementation of this contract — anything that doesn't make sense
  for the live proxy to do (CSV reading, simulated SL/TP triggering against
  candle highs/lows) is the only thing that needs to change. The
  `TradingDesk`-style internal accounting can live behind the proxy too if
  useful, kept in sync with the exchange's account view.
- **No simulated state in production.** Once live, account data must come from
  the exchange (with appropriate caching/rate-limiting), not from a local
  simulated balance. The numbers MEM sees for capital allocation must be the
  numbers that exist on the exchange.
- **Reconciliation is mandatory.** A crash that loses local state without
  reconciling against the exchange's open orders is a doubling-of-exposure
  bug. This is tracked under BUG-016/017.
- **Fail-safe is to do nothing.** If MarketProxy can't reach the exchange or
  is uncertain about state, the correct behaviour is to drop incoming
  `ValidatedTrade`s on the floor (with loud logging) rather than send them
  speculatively. Better to miss a trade than execute one against a stale view.
