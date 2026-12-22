#!/usr/bin/env bash
# ctrl_back_tiler.sh - Window placement tiling: pointer device selection and
# service installation (formerly the "Ctrl+Back window tiler").
#
# The caller must provide TARGET_HOME, TARGET_USER,
# the installer helpers msg(), run_as_target(), is_root(),
# reload_systemd_daemon(), and enable_systemd_service(), and the shared
# isc_capture_hotkey engine for the configurable trigger.

# Select a Back-button pointing device readable by the desktop user.
# Parameters: none; TARGET_USER is the account that runs the tiler service.
# Returns: zero and sets the selected device variables, or one when unavailable.
select_input_device() {
  printf 'parameters=none\n' >&2
  msg "Detecting pointing devices with back buttons for $TARGET_USER"
  local device_list
  if [ "$(id -un)" = "$TARGET_USER" ]; then
    device_list="$(lhs_bin list-pointers 2>/dev/null)" || device_list=""
  elif ensure_lhs_bin; then
    device_list="$(run_as_target "$HKS_BIN" list-pointers 2>/dev/null)" || device_list=""
  else
    device_list=""
  fi
  if [ -z "$device_list" ]; then
    msg "No Back-button pointing device is accessible to $TARGET_USER; check input permissions. The tiler service will be skipped."
    printf '1\n' >&2
    return 1
  fi
  if [ ! -t 0 ]; then
    local default_selected
    default_selected="$(echo "$device_list" | head -1)"
    HKS_SELECTED_INPUT_DEVICE="${default_selected%%|*}"
    SELECTED_INPUT_DEVICE_NAME="${default_selected##*|}"
    msg "Non-interactive mode detected; auto-selecting: $SELECTED_INPUT_DEVICE_NAME ($HKS_SELECTED_INPUT_DEVICE)"
    printf '0\n' >&2
    return 0
  fi

  local idx=0
  while IFS='|' read -r path name; do
    printf '  [%d] %s (%s)\n' "$idx" "$name" "$path"
    idx=$((idx + 1))
  done <<< "$device_list"
  printf '\nSelect your primary pointing device (0-%d):\n' "$((idx - 1))"
  read -r -p "> " selection
  if [[ "$selection" =~ ^[0-9]+$ ]] && [ "$selection" -lt "$idx" ]; then
    local selected
    selected="$(echo "$device_list" | sed -n "$((selection + 1))p")"
    HKS_SELECTED_INPUT_DEVICE="${selected%%|*}"
    SELECTED_INPUT_DEVICE_NAME="${selected##*|}"
    msg "Selected: $SELECTED_INPUT_DEVICE_NAME ($HKS_SELECTED_INPUT_DEVICE)"
    printf '0\n' >&2
    return 0
  fi
  local fallback_selected
  fallback_selected="$(echo "$device_list" | head -1)"
  HKS_SELECTED_INPUT_DEVICE="${fallback_selected%%|*}"
  SELECTED_INPUT_DEVICE_NAME="${fallback_selected##*|}"
  msg "No valid selection; using first detected: $SELECTED_INPUT_DEVICE_NAME"
  printf '0\n' >&2
  return 0
}

# Default modifier + mouse button that trigger window placement tiling.
WINDOW_PLACEMENT_TILING_MODIFIER_DEFAULT="Control"
WINDOW_PLACEMENT_TILING_BUTTON_DEFAULT="BTN_BACK"
WINDOW_PLACEMENT_TILING_SERVICE="window-placement-tiling.service"
WINDOW_PLACEMENT_TILING_LEGACY_SERVICE="ctrl-back-window-tiler.service"

# hks_notice_existing_env_var VAR [EXTRA_FILE...] — Print a notice when VAR
# already exists in the user's system before the installer writes it into a
# systemd unit. Checks the current environment, the target user's shell rc
# files, /etc/environment, the systemd user environment, and any extra files
# (e.g. an existing unit) given as extra arguments. Best-effort: never fails.
# Args: $1 — variable name; $@ — extra files to grep for "VAR=" lines.
hks_notice_existing_env_var() {
  local var="$1"; shift
  local where value
  if [[ -n "${!var:-}" ]]; then
    msg "Notice: $var already exists in the current environment (${!var}) - the installer will overwrite it in the service unit"
  fi
  local rc
  for rc in "$TARGET_HOME/.bashrc" "$TARGET_HOME/.profile" "$TARGET_HOME/.zshrc" /etc/environment; do
    if [ -f "$rc" ] && grep -qE "^[[:space:]]*(export[[:space:]]+)?$var=" "$rc" 2>/dev/null; then
      value="$(grep -E "^[[:space:]]*(export[[:space:]]+)?$var=" "$rc" 2>/dev/null | tail -1 | sed -E "s/^[[:space:]]*(export[[:space:]]+)?$var=//")"
      msg "Notice: $var already exists in $rc ($value) - the installer will overwrite it in the service unit"
    fi
  done
  if command -v systemctl >/dev/null 2>&1; then
    if value="$(run_as_target systemctl --user show-environment 2>/dev/null | grep -E "^$var=" | tail -1 | sed -E "s/^$var=//")" && [ -n "$value" ]; then
      msg "Notice: $var already exists in the systemd user environment ($value) - the installer will overwrite it in the service unit"
    fi
  fi
  local extra
  for extra in "$@"; do
    if [ -f "$extra" ] && grep -qE "^Environment=$var=" "$extra" 2>/dev/null; then
      value="$(grep -E "^Environment=$var=" "$extra" 2>/dev/null | tail -1 | sed -E "s/^Environment=$var=//")"
      msg "Notice: $var already exists in $extra ($value) - the installer will overwrite it"
    fi
  done
}

# Disable and remove the legacy ctrl-back-window-tiler unit, if installed.
# Parameters: none; reads TARGET_HOME.
# Returns: zero after migration or when no legacy unit exists.
migrate_legacy_window_placement_service() {
  local legacy_target="$TARGET_HOME/.config/systemd/user/$WINDOW_PLACEMENT_TILING_LEGACY_SERVICE"
  if [ -f "$legacy_target" ]; then
    run_as_target systemctl --user disable --now "$WINDOW_PLACEMENT_TILING_LEGACY_SERVICE" 2>/dev/null || true
    run_as_target rm -f "$legacy_target"
  fi
}

# Install the tiler binary for the target user and drop its Python predecessors.
# Parameters: $1 - built binary; $2 - installed path.
# Returns: zero on success, otherwise the failing install status.
install_window_placement_binary() {
  local bin_source="$1" bin_target="$2"
  if is_root; then
    install -D -m 0755 -o "$TARGET_USER" -g "$TARGET_USER" "$bin_source" "$bin_target"
  else
    install -D -m 0755 "$bin_source" "$bin_target"
  fi
  run_as_target rm -f \
    "$TARGET_HOME/.local/bin/ctrl_back_tile_right.py" \
    "$TARGET_HOME/.local/bin/hotkey_logging_utils.py"
}

# Write the tiler's systemd user unit.
# Parameters: $1 - unit path; $2 - installed binary; $3 - pinned device or empty;
#   $4 - trigger modifier; $5 - trigger mouse button.
# Returns: zero on success, otherwise the write status.
write_window_placement_unit() {
  local service_target="$1" bin_target="$2" device_filter="$3" modifier="$4" button="$5"
  run_as_target tee "$service_target" >/dev/null <<EOF
[Unit]
Description=Window placement tiling (modifier + mouse button half-tiler)
After=graphical-session.target
PartOf=graphical-session.target
StartLimitIntervalSec=60
StartLimitBurst=3

[Service]
Type=simple
ExecStart=$bin_target tiler
Restart=on-failure
RestartSec=2
MemoryHigh=32M
MemoryMax=64M
MemorySwapMax=0
Environment=HKS_CTRL_BACK_TILE_DEVICE=${device_filter:-}
Environment=HKS_WINDOW_PLACEMENT_TILE_MODIFIER=${modifier}
Environment=HKS_WINDOW_PLACEMENT_TILE_BUTTON=${button}

[Install]
WantedBy=default.target
EOF
}

# configure_window_placement_tiling_service — Install the window-placement
# tiling service (formerly the "Ctrl+Back window tiler"): a pointer-driven
# service that half-tiles the focused window when a configurable modifier is held
# and a configurable mouse button (Back/Forward) is pressed. The trigger is
# captured through the shared hotkey engine in mouse mode — press the modifier
# then the mouse Back/Forward button, or (when the mouse has no side buttons)
# the keyboard B/F stand-ins. Pins the unit to the device chosen by
# select_input_device and migrates any legacy ctrl-back-window-tiler unit.
# Deploys `lhs-tools` and starts `lhs-tools tiler`. Takes no arguments; reads
# HKS_SELECTED_INPUT_DEVICE.
configure_window_placement_tiling_service() {
  msg "Installing window placement tiling service"

  # Device selection belongs to this component alone: only prompt/detect when
  # the service is actually being installed, and only when a caller (or test)
  # hasn't already pinned HKS_SELECTED_INPUT_DEVICE. A missing device is a clean
  # skip, not an installer failure.
  if [[ -z "${HKS_SELECTED_INPUT_DEVICE:-}" ]]; then
    if ! select_input_device; then
      msg "No pointing device with a back button detected; skipping window placement tiling service."
      return 0
    fi
  fi

  # Capture the trigger (modifier + mouse Back/Forward) in mouse mode. The shared
  # engine returns "MOD[+MOD]|EVENT"; fall back to the Ctrl+Back default.
  local trigger modifier button
  trigger="$(isc_capture_hotkey HKS_WINDOW_PLACEMENT_TILING_TRIGGER \
    "${WINDOW_PLACEMENT_TILING_MODIFIER_DEFAULT}|${WINDOW_PLACEMENT_TILING_BUTTON_DEFAULT}" \
    "window placement tiling trigger" --mouse)"
  modifier="${trigger%%|*}"
  button="${trigger##*|}"
  [[ -z "$modifier" ]] && modifier="$WINDOW_PLACEMENT_TILING_MODIFIER_DEFAULT"
  [[ -z "$button" || "$button" == "$modifier" ]] && button="$WINDOW_PLACEMENT_TILING_BUTTON_DEFAULT"
  msg "Window placement tiling trigger: ${modifier} + ${button}"

  if ! ensure_lhs_bin; then
    msg "lhs-tools binary missing; skipping window placement tiling service."
    return 0
  fi
  local bin_source="$HKS_BIN"
  local bin_target="$TARGET_HOME/.local/bin/lhs-tools"
  local service_target="$TARGET_HOME/.config/systemd/user/$WINDOW_PLACEMENT_TILING_SERVICE"

  migrate_legacy_window_placement_service

  # Notify before writing the unit environment: each of these variables may
  # already exist in the user's shell rc files, /etc/environment, the systemd
  # user environment, the current environment, or a previous unit.
  hks_notice_existing_env_var HKS_CTRL_BACK_TILE_DEVICE "$service_target"
  hks_notice_existing_env_var HKS_WINDOW_PLACEMENT_TILE_MODIFIER "$service_target"
  hks_notice_existing_env_var HKS_WINDOW_PLACEMENT_TILE_BUTTON "$service_target"
  run_as_target mkdir -p "$(dirname "$service_target")" "$(dirname "$bin_target")"
  install_window_placement_binary "$bin_source" "$bin_target"
  write_window_placement_unit "$service_target" "$bin_target" \
    "${HKS_SELECTED_INPUT_DEVICE:-}" "$modifier" "$button"
  reload_systemd_daemon
  enable_systemd_service "$WINDOW_PLACEMENT_TILING_SERVICE"
}
