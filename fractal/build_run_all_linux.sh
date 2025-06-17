#!/bin/bash

# Array of package names (as defined in each Cargo.toml)
packages=("mission_control" "data_bridge" "trade_engine" "trade_controller")
# Matching display names for meta info (same order as packages)
display_names=("MissionControl" "DataBridge" "TradeEngine" "TradeController")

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

# Window positioning (optional, gnome-terminal doesn't guarantee exact pixel position)
start_x=0
start_y=0
offset_x=800    # horizontal spacing
width=845
height=1200

for i in "${!packages[@]}"; do
  package="${packages[$i]}"
  name="${display_names[$i]}"

  pos_x=$((start_x + (offset_x * i)))
  pos_y=$((start_y))

  window_title="FRACTAL - $name"

  tmp_script="/tmp/fractal_launch_$package.sh"

  cat > "$tmp_script" <<EOL
#!/bin/bash
cd "$workspace_root" || exit 1
clear

sleep 0.2
cols=\$(tput cols)

ascii_lines=(
  '       ______ ____   ___    ______ ______ ___     __  '
  '      / ____// __ \\ /   |  / ____//_  __//   |   / /  '
  '     / /_   / /_/ // /| | / /      / /  / /| |  / /   '
  '    / __/  / _, _// ___ |/ /___   / /  / ___ | / /___ '
  '   /_/    /_/ |_|/_/  |_|\____/  /_/  /_/  |_|/_____/ '
)

meta_lines=(
  ""
  "Future Ready Autonomous Crypto Trading Agent Laboratory"
  "$name - v0.3 - MACH-6"
  ""
)

for line in "\${ascii_lines[@]}"; do
  pad=\$(( (cols - \${#line}) / 2 ))
  printf "%*s%s\\n" \$pad "" "\$line"
  sleep 0.2
done

echo
printf '=%.0s' \$(seq 1 \$cols); echo

for line in "\${meta_lines[@]}"; do
  pad=\$(( (cols - \${#line}) / 2 ))
  printf "%*s%s\\n" \$pad "" "\$line"
  sleep 0.2
done

printf '=%.0s' \$(seq 1 \$cols); echo
echo

sleep 1

# Source environment in case cargo not in default PATH
source ~/.profile 2>/dev/null
source ~/.bashrc 2>/dev/null
export PATH="\$HOME/.cargo/bin:\$PATH"

cargo run --release -p "$package"

echo
read -p "Press ENTER to close this terminal..."
EOL

  chmod +x "$tmp_script"

  # Launch terminal in background
  gnome-terminal --title="$window_title" -- bash -c "$tmp_script" &

  # Give terminal time to launch
  sleep 0.2

  # Position window
  wmctrl -r "$window_title" -e 0,$pos_x,$pos_y,$width,$height

  echo "🚀 Launched $package in a new terminal window at position $pos_x,$pos_y."
done

echo "🎉 All modules launched!"


