#!/usr/bin/env python3
"""Memory of an app on a real iPhone, from an Instruments Activity Monitor recording.

    device-mem.py <live.xml> <app process name>

live.xml is `xctrace export --xpath` of the table activity-monitor-process-live. Prints the
last physical footprint ("Memory" in Instruments, what iOS counts against an app), in MB, of
the app's process and of the WebKit processes started after it (a higher pid; on iOS their
responsible process is not the app, so that column cannot tell whose they are; start the app,
touch nothing else on the phone, and record):

    app web gpu net total
"""
import sys
import xml.etree.ElementTree as ET

path, name = sys.argv[1], sys.argv[2]
seen = {}  # id -> element: xctrace writes a value once and refers to it by ref afterwards


def real(e):
    if e is None:
        return None
    if "id" in e.attrib:
        seen[e.attrib["id"]] = e
    return seen[e.attrib["ref"]] if "ref" in e.attrib else e


def pid_of(e):
    p = real(e.find("pid")) if e is not None else None
    return int(p.text) if p is not None and p.text else None


last = {}  # pid -> (process name, footprint in bytes)
for _, row in ET.iterparse(path):
    if row.tag != "row":
        continue
    for e in row.iter():
        if "id" in e.attrib:
            seen[e.attrib["id"]] = e
    proc = real(row.find("process"))
    mem = real(row.find("size-in-bytes"))  # the first one: memory-physical-footprint
    if proc is None or mem is None or not mem.text:
        continue
    pid = pid_of(proc)
    last[pid] = (proc.attrib.get("fmt", ""), int(mem.text))

apps = [p for p, (n, _) in last.items() if n.startswith(name + " (")]
if not apps:
    sys.exit(f"device-mem.py: no process named {name} in {path}")
app = max(apps)
mb = lambda b: b / 1048576
tot = {"app": mb(last[app][1]), "web": 0.0, "gpu": 0.0, "net": 0.0}
for p, (n, b) in last.items():
    if p <= app:
        continue
    for key, part in (("web", "WebContent"), ("gpu", "GPU"), ("net", "Networking")):
        if part in n:
            tot[key] += mb(b)
print("%.1f %.1f %.1f %.1f %.1f" % (tot["app"], tot["web"], tot["gpu"], tot["net"], sum(tot.values())))
