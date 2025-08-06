    
## Model Exporting
```
#region Export trained model to ONNX
# Load the saved policy model
policy = torch.load("models_dir/final_policy_model.pt", weights_only=False)
policy.eval()

# Then use ONNX export
dummy_input = torch.randn(1, 1056)
dummy_input = (1, 1056)
dummy_input = torch.randn(1056, 1)
torch.onnx.export(
     policy,
     dummy_input,
     "policy.onnx",
     input_names=["input"],
     output_names=["output"],
     dynamic_axes={"input": {0: "batch_size"}, "output": {0: "batch_size"}},
     opset_version=17,
     dynamo=True, 
     report=True
)

model = PPO.load("models_dir/PPO_trading_agent_0.zip", device="cpu")
onnx_policy = OnnxableSB3Policy(model.policy)

# Get the device the model is on
print(model.observation_space.shape)
device = next(onnx_policy.parameters()).device

# Create dummy input for export
dummy_input = torch.randn(1, *model.observation_space.shape).to(device)
dummy_input = torch.randn(1, *model.observation_space.shape)

torch.onnx.export(
    onnx_policy,
    dummy_input,
    "rl_trading_agent_0.onnx",
    input_names=["input"],
    output_names=["output"],
    opset_version=22,
    dynamo=True
)
```