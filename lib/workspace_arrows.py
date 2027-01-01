"""Print only the GNOME movement bindings that need an update."""

import ast
import re
import sys

MOVEMENT = re.compile(r"move-to-(?:workspace|monitor)-(?:left|right|up|down)")
RESERVED = re.compile(r"(?:<super><shift>|<shift><super>)(?:left|right|up|down)", re.I)

for line in sys.stdin:
    schema, key, current = line.split(maxsplit=2)
    if schema != "org.gnome.desktop.wm.keybindings" or not MOVEMENT.fullmatch(key):
        continue
    bindings = ast.literal_eval(current.removeprefix("@as "))
    remaining = [value for value in bindings if not RESERVED.fullmatch(value)]
    if remaining != bindings:
        print(key, remaining)
