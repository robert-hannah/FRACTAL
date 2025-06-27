# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard

# Package

# Local
from src.trading_desk.direction import Direction


class Trade:
    def __init__(self, direction: Direction, entry_price: float, take_profit: float, stop_loss: float,
                 size: float = 100.0):
        self.direction = direction
        self.entry_price = entry_price
        self.size = size
        self.take_profit = take_profit
        self.stop_loss = stop_loss
        self.result = None
