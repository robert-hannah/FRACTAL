# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard
import os

# Package
import torch
from stable_baselines3 import PPO

# Local


class RLController:

    def __init__(self):
        self.algo_name = "PPO"
        self.models_dir = "models_dir/"
        self.log_dir = "logs/"


    def run(self, env):
        if not os.path.exists(self.models_dir):
            os.makedirs(self.models_dir)

        if not os.path.exists(self.log_dir):
            os.makedirs(self.log_dir)

        env.reset()

        # Multi-layer perceptron policy - this doesn't ever really need to change
        model = PPO("MlpPolicy", env, verbose=1, device="cpu", tensorboard_log=self.log_dir)

        timesteps = 100_000
        for i in range(10):
            model.learn(
                total_timesteps=timesteps,
                reset_num_timesteps=False,
                tb_log_name=f"{self.algo_name}_trading_agent "
            )
            model.path = f"{self.models_dir}/{self.algo_name}_trading_agent_{i * timesteps}"
            model.save(model.path)

        # Training finished, save the PyTorch policy
        torch.save(model.policy.state_dict(), f"{self.models_dir}/final_policy_state_model.pt")
        torch.save(model.policy, f"{self.models_dir}/final_policy_model.pt")
