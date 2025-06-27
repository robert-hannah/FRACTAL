## Welcome to Environment_1

### Motivation
To create a first pass of a trading desk simulation environment to 
host the training of Reinforcement Learning trading agents. This is required to ensure that agents are trained in an environment which is representative of real trading desk and market behaviours, allowing for a smooth transition from the training environment to a live environment.

### Simulated Features
The combination of the following features should create an adequately challenging environment for the trading agents to learn in, making them suitable to deploy into a live trading environment.

- Market data price feeds (Kraken data)
- Real time indicators (Homegrown RSI, MACD, EMA, SMA)
- Order execution simulation (i.e., how orders are filled based on the order book and market latency)
- Slippage simulation (i.e., the difference between the expected price of a trade and the actual price provided by the trading desk based on market momentum)
- Transaction costs simulation (i.e., fees associated with executing trades)
- Automatic selling at stop loss and take profit levels

### RL Agent Reward Structure
The reward structure for the RL agents will be designed to encourage profitable trading strategies while discouraging excessive
risk-taking. Based off current knowledge, rewards will be structured based on:
- Taking volatile positions (high risk, unclear profit -> penalise)
- Unnecessary trades (fees, churn -> penalise)
- Good Sharpe or Sortino ratio (risk-adjusted reward scheme -> reward)
- Raw trade profitability (reward)
- Making successful trades with large risk/reward ratios (reward, although Sortino should handle this so maybe pass)
- Opportunity cost (prefer cash when uncertain -> reward)

*ya kno, just to keep it shrimple!*
