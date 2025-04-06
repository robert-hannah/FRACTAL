#!/bin/bash

# Array of package names (as defined in each Cargo.toml)
packages=("mission_control" "data_bridge" "trade_engine" "trade_controller")

# Absolute path to workspace root
workspace_root="$(pwd)"
echo "Workspace root: $workspace_root"

# Compile all packages
for package in "${packages[@]}"; do
  echo "🔨 Building $package..."
  echo "Running: cargo build --release -p $package"
  cargo build --release -p "$package"
  if [ $? -ne 0 ]; then
    echo "❌ Failed to build $package. Aborting."
    exit 1
  fi
  echo "✅ $package built successfully."
done

echo "✅ All packages built successfully. Launching executables..."

# Window positioning
start_x=0
start_y=0
offset_x=840    # horizontal spacing
offset_y=497    # vertical spacing
width=840
height=471

for i in "${!packages[@]}"; do
  package="${packages[$i]}"
  pos_x=$((start_x + (offset_x * (i % 2))))
  pos_y=$((start_y + (i / 2) * offset_y))

  # Set the title based on the package
  window_title="  FRACTAL - $package  "

  osascript <<EOF
tell application "Terminal"
  activate
  do script "cd \"$workspace_root\" && cargo run --release -p $package"
  delay 0.2
  set bounds of front window to {$pos_x, $pos_y, $((pos_x + width)), $((pos_y + height))}
  set custom title of front window to "$window_title"
end tell
EOF

  echo "🚀 Launched $package in a new Terminal window."
done

echo "🎉 All modules launched!"
