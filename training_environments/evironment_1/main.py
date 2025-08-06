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
import torch
from stable_baselines3 import PPO

# Local
from src.data_processing import CandleExtractor, DataCleaner, ValueNormaliser
from src.reinforcement_learning.rl_controller import RLController
from src.trading_desk.trading_desk import TradingDesk
from src.internal_types.candle import Candle
from src.reinforcement_learning.trading_env import TradingEnv
from src.reinforcement_learning.onnx_policy import OnnxableSB3Policy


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

    #region Train model
    # tensorboard --logdir=./ --port=6006
    # trading_env = TradingEnv(price_data, feature_data, trading_desk, 9500)
    # rl_controller = RLController()
    # rl_controller.run(trading_env)

    #endregion

    #region Export trained model to ONNX
    model = PPO.load("models_dir/PPO_trading_agent_900000.zip", device="cpu")
    onnx_policy = OnnxableSB3Policy(model.policy)

    # Create dummy input for export
    dummy_input = torch.randn(1, *model.observation_space.shape)

    torch.onnx.export(
        onnx_policy,
        dummy_input,
        "onnx_out/rl_trading_agent_0.onnx",
        input_names=["input"],
        output_names=["output"],
        opset_version=22,
        dynamo=True,
        do_constant_folding=True,
        external_data=False,
        export_params=True,
    )
    #endregion

    # region Backtesting
    # TODO: Backtesting framework
    # end region

def print_file_sizes(config, prices, features):
    if config['environment_1_config']['print_file_sizes'].lower() == "true":
        print(f"\nPriceSeriesRegistries length: {len(prices)} items,  "
              f"sized at: {(asizeof.asizeof(prices) / 1e6):.2f}MB\n"
              f"FeatureSetRegistries length:  {len(features)} items,  "
              f"sized at: {(asizeof.asizeof(features) / 1e6):.2f}MB")

if __name__ == '__main__':
    train_an_agent()
