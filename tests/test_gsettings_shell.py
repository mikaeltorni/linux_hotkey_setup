"""Behaviour of the shell functions that edit or read live GSettings lists."""

import subprocess
from pathlib import Path

import pytest

ROOT_DIR = Path(__file__).resolve().parents[1]
CUSTOM = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings"


def run_with_gsettings(tmp_path, get_output, list_output, command, setup=""):
    """Run one library function against a recording gsettings stub.

    Parameters: tmp_path - scratch directory; get_output - text of `gsettings get`;
        list_output - text of `list-recursively`; command - shell code to run;
        setup - extra shell code run after the library is loaded.
    Returns: the completed process and the recorded mutating calls.
    """
    print(f"get_output={get_output!r}, list_output={list_output!r}, command={command!r}, setup={setup!r}")
    calls = tmp_path / "calls"
    calls.write_text("")
    (tmp_path / "get").write_text(get_output)
    (tmp_path / "list").write_text(list_output)
    script = f"""set -euo pipefail
SCRIPT_DIR={str(ROOT_DIR)!r}; CONFIG_DIR="$SCRIPT_DIR/configs"
TARGET_USER=$(id -un); TARGET_HOME={str(tmp_path)!r}
source .installer-support/installer_helpers.sh
source .installer-support/hotkey_capture.sh
source lib/hotkeys_setup.sh
source lib/lifecycle.sh
run_as_target() {{ "$@"; }}
gsettings() {{
  case "$1" in
    get) cat "$TARGET_HOME/get" ;;
    list-recursively) [[ "$2" != org.gnome.desktop.wm.keybindings ]] || cat "$TARGET_HOME/list" ;;
    *) printf '%s\\n' "$*" >> "$TARGET_HOME/calls" ;;
  esac
}}
{setup}
{command}
"""
    proc = subprocess.run(["bash", "-c", script], cwd=ROOT_DIR, text=True, capture_output=True, timeout=300)
    recorded = calls.read_text().splitlines()
    print(recorded)
    return proc, recorded


@pytest.mark.parametrize(
    "current, expected",
    [
        (f"['{CUSTOM}/a/', '{CUSTOM}/custom-screenshot/']", f"['{CUSTOM}/a/']"),
        (f"['{CUSTOM}/custom-screenshot/']", "[]"),
        ("@as []", "[]"),
    ],
)
def test_uninstall_screenshot_keeps_other_shortcuts(tmp_path, current, expected):
    """Drop only the screenshot path and reset both screenshot keys.

    Parameters: tmp_path - scratch directory; current - stored list; expected - list written.
    Returns: None.
    """
    print(f"current={current!r}, expected={expected!r}")
    proc, calls = run_with_gsettings(tmp_path, current, "", "uninstall_screenshot")
    media = "org.gnome.settings-daemon.plugins.media-keys"
    assert proc.returncode == 0, proc.stderr
    assert calls == [
        f"set {media} custom-keybindings {expected}",
        f"reset {media} screenshot",
        f"reset {media} screenshot-clip",
    ]
    print(None)


def test_conflict_candidates_list_every_accelerator(tmp_path):
    """Print one tab-separated line per accelerator and skip other values.

    Parameters: tmp_path - scratch directory.
    Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    schema = "org.gnome.desktop.wm.keybindings"
    listing = (
        f"{schema} close ['<Alt>F4', '<Super>q']\n{schema} empty @as []\n{schema} blank ['']\n"
        f"{schema} flag true\n{schema} text 'x'\nbroken\n\n"
    )
    proc, _ = run_with_gsettings(tmp_path, "", listing, "hotkey_wm_conflict_candidates")
    assert proc.returncode == 0, proc.stderr
    assert proc.stdout.splitlines() == [f"{schema} close\t<Alt>F4", f"{schema} close\t<Super>q"]
    print(None)


def test_failed_helper_never_overwrites_the_shortcut_list(tmp_path):
    """Leave the stored list alone when lhs-tools cannot run.

    Parameters: tmp_path - scratch directory.
    Returns: None.
    """
    print(f"tmp_path={tmp_path}")
    proc, calls = run_with_gsettings(
        tmp_path, "['/keep/']", "", "uninstall_screenshot", "ensure_lhs_bin() { return 1; }"
    )
    assert proc.returncode == 0, proc.stderr
    assert [call.split()[0] for call in calls] == ["reset", "reset"]
    print(None)
