#!/bin/sh
# Memory of a calculator app on a real iPhone: the same rounds as measure.sh (idle 15 s after
# the start; used after the same driven script), read from a 3 s Instruments Activity Monitor
# recording by device-mem.py, since footprint(1) does not reach a phone.
#
#   device-measure.sh <device udid> <bundle id> <process name> <label> [rounds]
#
# The phone must be unlocked and stay on the app; the app must be signed for development.
set -e
here=$(cd "$(dirname "$0")" && pwd)
udid=$1; id=$2; proc=$3; label=$4; rounds=${5:-3}
drive=$(sed -n "s/^drive='\(.*\)'$/\1/p" "$here/measure.sh")
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

one() { # mode -> "app web gpu net total"
    if [ "$1" = used ]; then
        xcrun devicectl device process launch --terminate-existing --device "$udid" "$id" --eval "$drive" >/dev/null 2>&1
        sleep 28
    else
        xcrun devicectl device process launch --terminate-existing --device "$udid" "$id" >/dev/null 2>&1
        sleep 15
    fi
    rm -rf "$tmp/t.trace"
    xcrun xctrace record --device "$udid" --template 'Activity Monitor' --all-processes --time-limit 3s --output "$tmp/t.trace" >/dev/null 2>&1
    xcrun xctrace export --input "$tmp/t.trace" --xpath '/trace-toc/run[@number="1"]/data/table[@schema="activity-monitor-process-live"]' > "$tmp/live.xml" 2>/dev/null
    rm -rf "$tmp/t.trace"
    python3 "$here/device-mem.py" "$tmp/live.xml" "$proc"
}

echo "# $label ($id), MB of physical footprint: app, WebContent, GPU, Networking, total"
i=1
while [ $i -le "$rounds" ]; do
    echo "$label idle $i: $(one idle)"
    echo "$label used $i: $(one used)"
    i=$((i + 1))
done
