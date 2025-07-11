

import gymnasium
from stable_baselines3 import PPO
import os

ALGO_NAME = "PPO"

models_dir = "models_dir/" + ALGO_NAME
log_dir = "logs/" + ALGO_NAME

if not os.path.exists(models_dir):
    os.makedirs(models_dir)

if not os.path.exists(log_dir):
    os.makedirs(log_dir)

env = gymnasium.make("LunarLander-v3")
env.reset()

# Multi-layer perceptron policy - this doesn't ever really need to change
model = PPO("MlpPolicy", env, verbose=1, device="cpu", tensorboard_log=log_dir)

TIMESTEPS = 300_000
for i in range(30):
    model.learn(total_timesteps=TIMESTEPS, reset_num_timesteps=False, tb_log_name=f"{ALGO_NAME}_LunarLander")
    model.save(f"{models_dir}/{ALGO_NAME}_lunarlander_{i * TIMESTEPS}")

# print(f"Using device: {model.device}")

# epsiodes = 10
# for episode in range(epsiodes):
#     observation, info = env.reset()
#     done = False
#     while not done:
#         env.render()
#         # action, _states = model.predict(observation)
#         observation, reward, done, truncated, info = env.step(env.action_space.sample())

env.close()
