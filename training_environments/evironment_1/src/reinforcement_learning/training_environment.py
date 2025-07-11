# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard

# Package
import torch
from torchrl.envs import EnvBase

from torchrl.data import TensorSpec
from tensordict.nn import TensorDictModule
from tensordict.nn import LazyStackedTensorDict
from torchrl.data.datasets.utils import _map_dict


# Local


class TrainingEnvironment(EnvBase):
    def __init__(self, config, price_data, feature_data, candles_1m):
        super().__init__()
        self.config = config
        self.price_data = price_data
        self.feature_data = feature_data
        self.timestamps = [entry['time_of_validity_ms'] for entry in price_data]
        self.current_index = 0
        self.episode_returns = []

        # RL API
        self.action_spec = TensorSpec(shape=torch.Size([1]), dtype=torch.int64, device="cpu")  # 0=Hold, 1=Buy, 2=Sell
        self.observation_spec = TensorSpec(shape=torch.Size([self._get_obs_dim()]), dtype=torch.float32, device="cpu")

        # Trading Desk
        self.candles_1m = candles_1m
        self.trading_desk = TradingDesk(config, candles_1m)
        self.normalisation_factor = 0.0  # get this from config if needed