#-----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard
from typing import Any
import json

# Package
import xmltodict
from pympler import asizeof
import numpy as np

# Local
from src.data_processing.candle_extraction import CandleExtractor
from src.data_processing.value_normalisation import ValueNormaliser
from src.trading_desk.trading_desk import TradingDesk
from src.internal_types.candle import Candle


def train_an_agent():
    # Load config
    print("\nLoading configuration...")
    with open("configuration.xml", "r", encoding="utf-8") as f:
        config: dict[str, Any] = xmltodict.parse(f.read())
    print("Config loaded successfully")

    # Load all price and feature data into RAM
    print("\nLoading data...")
    with open("./../../fractal/out/data_bridge/PriceSeriesRegistries_BTCUSD_20250622081120.json", "r") as f:
        price_data: dict[str, Any] = json.load(f)
        print("Price data loaded successfully")
    with open("./../../fractal/out/data_bridge/FeatureSetRegistries_BTCUSD_20250622081120.json", "r") as f:
        feature_data: dict[str, Any] = json.load(f)
        print("Feature data loaded successfully")
    print("All data loaded successfully")

    print(f"\nPriceSeriesRegistries length: {len(price_data['records'])} items,  "
          f"sized at: {(asizeof.asizeof(price_data) / 1e6):.2f}MB\n"
          f"FeatureSetRegistries length:  {len(feature_data['records'])} items,  "
          f"sized at: {(asizeof.asizeof(feature_data) / 1e6):.2f}MB")

    # Data pre-processing operations
    # Build 1M candles dict based on timestamp
    candles_1m: dict[np.uint64, Candle] = CandleExtractor.extract_1m_candles(price_data)
    # Normalise price and feature data for RL
    price_data, feature_data = ValueNormaliser.normalise_prices_to_zero_upwards(prices=price_data, features=feature_data)

    # Initialise TradingDesk (to fill orders, return trade results, market simulation, etc.)
    trading_desk = TradingDesk(config, candles_1m)

    ## Main RL loop
    # Feed in data (but truncate last 100 entries first!)
    # Trade is suggested
    # TradingDesk makes the trade and returns the trade result
    # Result is processed into Sortino ratio etc
    # Fed back into RL reward model
    # Reward is returned to RL model

    # Once model converges, save to a file?

    # Backtesting framework?

    # Plot results

if __name__ == '__main__':
    train_an_agent()
