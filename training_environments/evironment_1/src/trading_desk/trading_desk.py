# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard
from typing import Any
import time
import random

# Package

# Local
from src.trading_desk.trade import Trade
from src.trading_desk.direction import Direction


class TradingDesk:
    """
    Responsibilities:
    - Accept trades
    - Automatically close trades which hit TP/SL
    - Return trade results in terms of P/L
    - Simulate slippage based off current price momentum
    - Simulate market latency
    - Simulate order books
    - Simulate transaction costs
    """

    def __init__(self, config: dict[str, Any]):
        config = config['environment_1_config']['trading_desk']
        self.trades: list[Trade] = []
        self.spread             = float(config['spread'])
        self.fee_rate           = float(config['fee_rate'])
        self.latency_ms         = int(config['latency_ms'])
        self.slippage_factor    = float(config['slippage_factor'])
        self.order_book_depth   = int(config['order_book_depth'])

    # TODO: This all needs a big think!

    def make_trade(self, direction: Direction, price: float, size: float, tp: float, sl:float) -> Trade:
        """Opens a new trade with simulated latency/slippage/spread."""
        # Simulate latency
        time.sleep(self.latency_ms / 1000)

        # Simulate slippage
        slip = self._simulate_slippage(price, direction)
        entry_price = price + slip

        # Include spread
        entry_price += self._get_spread(direction)

        trade = Trade(direction, entry_price, size, tp, sl)
        self.trades.append(trade)
        return trade

    def update_trades(self, current_price: float) -> list[dict[str, Any]]:
        """Checks open trades against current price and closes if TP/SL hit."""
        results = []
        for trade in self.trades:
            if not trade.open:
                continue

            exit_price = None

            if trade.direction == "long":
                if trade.tp and current_price >= trade.tp:
                    exit_price = trade.tp
                elif trade.sl and current_price <= trade.sl:
                    exit_price = trade.sl
            elif trade.direction == "short":
                if trade.tp and current_price <= trade.tp:
                    exit_price = trade.tp
                elif trade.sl and current_price >= trade.sl:
                    exit_price = trade.sl

            if exit_price:
                trade.open = False
                exit_price += self._get_spread("exit")  # Assume same spread on exit
                trade.exit_price = exit_price
                trade.pnl = self._calculate_pnl(trade)
                results.append({
                    "direction": trade.direction,
                    "entry": trade.entry_price,
                    "exit": trade.exit_price,
                    "size": trade.size,
                    "pnl": trade.pnl,
                })

        return results

    def _simulate_slippage(self, price: float, direction: Direction) -> float:
        """Apply slippage proportional to price and direction."""
        slip_pct = self.slippage_factor * random.uniform(0.5, 1.5)
        return price * slip_pct * (1 if direction == Direction.Long else -1)

    def _get_spread(self, direction: Direction) -> float:
        """Simulates spread added to execution."""
        return self.spread if direction == Direction.Long else -self.spread

    def _calculate_pnl(self, trade: Trade) -> float:
        """Compute net profit/loss, including fees."""
        gross_pnl = (trade.exit_price - trade.entry_price) * trade.size
        if trade.direction == "short":
            gross_pnl *= -1

        cost = (trade.entry_price + trade.exit_price) * trade.size * self.fee_rate
        return gross_pnl - cost
