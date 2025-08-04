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
from src.data_processing import CandleExtractor, DataCleaner, ValueNormaliser
from src.reinforcement_learning.rl_controller import RLController
from src.trading_desk.trading_desk import TradingDesk
from src.internal_types.candle import Candle
from src.reinforcement_learning.trading_env import TradingEnv


def train_an_agent():
    #region File Loading

    # Load config
    print("\nLoading configuration...")
    with open("configuration.xml", "r", encoding="utf-8") as f:
        config: dict[str, Any] = xmltodict.parse(f.read())
    print("Config loaded successfully")

    # Load all price and feature data into RAM
    print("\nLoading data...")
    with open("./../../fractal/out/data_bridge/PriceSeriesRegistries_BTCUSD_20250622081120.json", "r") as f:
        price_data: list[dict[str, Any]] = json.load(f)['records']
        print("Price data loaded successfully")
    with open("./../../fractal/out/data_bridge/FeatureSetRegistries_BTCUSD_20250622081120.json", "r") as f:
        feature_data: list[dict[str, Any]] = json.load(f)['records']
        print("Feature data loaded successfully")
    print("All data loaded successfully")
    print_file_sizes(config, price_data, feature_data)

    #endregion

    #region Data Pre-Processing and Initialise TradingDesk
    print("\nCleaning data...")
    # Build 1M candles dict based on timestamp for TradingDesk
    candles_1m: dict[np.uint64, Candle] = CandleExtractor.extract_1m_candles(price_data)
    trading_desk = TradingDesk(config, candles_1m)

    # Normalise price and feature data for RL
    if config['environment_1_config']['data_cleaning']['normalise_values'].lower() == "true":
        price_data, feature_data = ValueNormaliser.normalise_prices_to_zero_upwards(prices=price_data, features=feature_data)

    # Remove unwanted data for RL
    price_data = DataCleaner.remove_last_entries(config, price_data)
    price_data = DataCleaner.remove_unwanted_price_values(config, price_data)

    print("Data cleaned successfully")
    print_file_sizes(config, price_data, feature_data)

    #endregion

    #region Train Model
    # tensorboard - -logdir =./ --port = 6006

    trading_env = TradingEnv(price_data, feature_data, trading_desk, 9500)
    rl_controller = RLController()
    rl_controller.run(trading_env)

    #endregion

    #region Handle RL Model Result
    # Once model converges, save to a file?
    #endregion

    # region Backtesting
    # Backtesting framework?
    # Plot results
    # end region


def print_file_sizes(config, prices, features):
    if config['environment_1_config']['print_file_sizes'].lower() == "true":
        print(f"\nPriceSeriesRegistries length: {len(prices)} items,  "
              f"sized at: {(asizeof.asizeof(prices) / 1e6):.2f}MB\n"
              f"FeatureSetRegistries length:  {len(features)} items,  "
              f"sized at: {(asizeof.asizeof(features) / 1e6):.2f}MB")

if __name__ == '__main__':
    train_an_agent()
