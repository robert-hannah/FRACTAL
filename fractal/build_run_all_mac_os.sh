# So this doesn't work anymore, cba fixing it

##!/bin/bash
#
## Array of package names (as defined in each Cargo.toml)
#packages=("mission_control" "data_orchestrator" "signal_engine" "market_exposure_manager")
## Matching display names for meta info (same order as packages)
#display_names=("MissionControl" "DataOrchestrator" "SignalEngine" "MarketExposureManager")
#
#
## Absolute path to workspace root
#workspace_root="$(pwd)"
#echo "Workspace root: $workspace_root"
#
## Compile all packages
#for package in "${packages[@]}"; do
#  echo "🔨 Building $package..."
#  echo "Running: cargo build --release -p $package"
#  cargo build --release -p "$package"
#  if [ $? -ne 0 ]; then
#    echo "❌ Failed to build $package. Aborting."
#    exit 1
#  fi
#  echo "✅ $package built successfully."
#done
#
#echo "✅ All packages built successfully. Launching executables..."
#
## Window positioning
#start_x=0
#start_y=0
#offset_x=840    # horizontal spacing
#offset_y=497    # vertical spacing
#width=840
#height=471
#
#for i in "${!packages[@]}"; do
#  package="${packages[$i]}"
#  name="${display_names[$i]}"
#
#  pos_x=$((start_x + (offset_x * (i % 2))))
#  pos_y=$((start_y + (i / 2) * offset_y))
#
#  # Set the title based on the package
#  window_title="  FRACTAL - $name  "
#
#  # Create a temporary script for each package
#  tmp_script="/tmp/fractal_launch_$package.sh"
#
#  cat > "$tmp_script" <<EOL
##!/bin/bash
#cd "$workspace_root"
#clear
#
## Ensure terminal has resized
#sleep 0.2
#cols=\$(tput cols)
#
## ASCII logo
#ascii_lines=(
#  '       ______ ____   ___    ______ ______ ___     __  '
#  '      / ____// __ \ /   |  / ____//_  __//   |   / /  '
#  '     / /_   / /_/ // /| | / /      / /  / /| |  / /   '
#  '    / __/  / _, _// ___ |/ /___   / /  / ___ | / /___ '
#  '   /_/    /_/ |_|/_/  |_|\____/  /_/  /_/  |_|/_____/ '
#)
#
## Meta info
#meta_lines=(
#  ""
#  "Framework for Real-time Autonomous Crypto Trading and Adaptive Learning"
#  "$name - v0.4 - DARK HORIZON"
#  ""
#)
#
## Print ASCII art centered
#for line in "\${ascii_lines[@]}"; do
#  pad=\$(( (cols - \${#line}) / 2 ))
#  printf "%*s%s\\n" \$pad "" "\$line"
#  sleep 0.2
#done
#
#echo
#
## Full-width separator
#printf '=%.0s' \$(seq 1 \$cols); echo
#
## Print meta lines centered
#for line in "\${meta_lines[@]}"; do
#  pad=\$(( (cols - \${#line}) / 2 ))
#  printf "%*s%s\\n" \$pad "" "\$line"
#  sleep 0.2
#done
#
## Bottom separator
#printf '=%.0s' \$(seq 1 \$cols); echo
#echo
#
#sleep 1
#cargo run --release -p "$package"
#EOL
#
#  chmod +x "$tmp_script"
#
#  # Use AppleScript to open a new terminal window and run the script
#  osascript -e "
#tell application \"Terminal\"
#  activate
#  do script \"$tmp_script\"
#  delay 0.2
#  set bounds of front window to {$pos_x, $pos_y, $((pos_x + width)), $((pos_y + height))}
#  set custom title of front window to \"$window_title\"
#end tell"
#
#  echo "🚀 Launched $package in a new Terminal window."
#
#done
#
#echo "🎉 All modules launched!"
