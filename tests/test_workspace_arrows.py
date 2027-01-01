"""Exercise workspace migration against isolated GNOME keyfiles."""

import subprocess
from pathlib import Path


def test_workspace_behavior_releases_arrows(tmp_path):
    """Check clean installs, upgrades and repeat runs with unrelated alternatives.
    Parameters: tmp_path provides private desktop settings.
    Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    script = r"""
set -euo pipefail
export GSETTINGS_BACKEND=keyfile XDG_CONFIG_HOME="$1"
source .installer-support/installer_helpers.sh
source lib/hotkeys_setup.sh
source lib/lifecycle.sh
# Run only against the private keyfile.
# Parameters: $@ is the requested desktop command.
# Returns: The command status.
run_as_target() {
    printf 'command=%s\n' "$*" >&2
    local status=0
    "$@" || status=$?
    printf 'result=%s\n' "$status" >&2
    return "$status"
}
schema=org.gnome.desktop.wm.keybindings
configure_workspace_behavior
detect_workspace_behavior
for direction in Left Right Up Down; do
    [[ "$(gsettings get "$schema" "move-to-monitor-${direction,,}")" == '@as []' ]]
    for kind in workspace monitor; do
        key="move-to-$kind-${direction,,}"
        gsettings set "$schema" "$key" "['<Shift><Super>$direction', '<Alt>$direction', '<Super><Shift>Left', '<Super><Shift><Alt>$direction']"
        if detect_workspace_behavior; then echo "undetected $key" >&2; exit 1; fi
        configure_workspace_behavior
        detect_workspace_behavior
    done
done
configure_workspace_behavior
for direction in Left Right Up Down; do
    for kind in workspace monitor; do
        key="move-to-$kind-${direction,,}"
        [[ "$(gsettings get "$schema" "$key")" == "['<Alt>$direction', '<Super><Shift><Alt>$direction']" ]]
    done
done
"""
    subprocess.run(
        ["bash", "-c", script, "bash", str(tmp_path)],
        cwd=Path(__file__).resolve().parents[1],
        check=True,
    )
    print("result=None")
