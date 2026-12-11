#!/bin/sh
# Memory of a calculator app in an iOS simulator: the app's own process and the web view's
# processes (WebContent, GPU, Networking) it starts, each by its physical footprint (what
# iOS counts against an app), as footprint(1) reports it.
#
#   measure.sh <simulator udid> <bundle id> <label> [rounds]
#
# Each round: the app is ended and started again, then measured twice:
#   idle  15 s after the start, nothing touched
#   used  after the same script has pressed 420 keys (60 sums), opened the dashboard and
#         walked its Month, Week, Day and Sums views; measured 12 s after it ends
# Both apps take `--eval <js>` on their command line and have the same data- attributes,
# so the script is the same for both.
set -e
udid=$1; id=$2; label=$3; rounds=${4:-3}
drive='(async () => { const s = (ms) => new Promise((r) => setTimeout(r, ms)); const tap = (q) => { const e = document.querySelector(q); if (e) e.click(); }; await s(1500); for (let i = 0; i < 60; i++) { for (const k of [String(1 + i % 9), String(i % 10), "+", String(3 + i % 7), "*", "7", "="]) { tap(`[data-key="${k}"]`); await s(15); } } tap("[data-history]"); await s(600); for (const v of ["month", "week", "day", "sums"]) { tap(`[data-view="${v}"]`); await s(500); } document.title = "driven"; })()'

sim=$(pgrep -f "launchd_sim.*$udid" | head -1)
[ -n "$sim" ] || { echo "measure.sh: simulator $udid is not booted" >&2; exit 1; }

mb() { # pid -> its physical footprint in MB, as footprint prints it
    footprint -p "$1" 2>/dev/null | awk '/phys_footprint:/ { v = $2; u = $3; if (u == "KB") v = v / 1024; if (u == "GB") v = v * 1024; printf "%.1f", v; exit }'
}

one() { # mode -> "app web gpu net total"
    mode=$1
    xcrun simctl terminate "$udid" "$id" >/dev/null 2>&1 || true
    sleep 2
    before=$(pgrep -P "$sim" -f "com.apple.WebKit" | sort | tr '\n' ' ')
    if [ "$mode" = used ]; then
        pid=$(xcrun simctl launch "$udid" "$id" --eval "$drive" | awk '{ print $NF }')
        sleep 28
    else
        pid=$(xcrun simctl launch "$udid" "$id" | awk '{ print $NF }')
        sleep 15
    fi
    app=$(mb "$pid"); web=0; gpu=0; net=0
    for p in $(pgrep -P "$sim" -f "com.apple.WebKit" | sort); do
        case " $before " in *" $p "*) continue ;; esac
        name=$(ps -p "$p" -o comm= | sed 's|.*/||')
        m=$(mb "$p"); [ -n "$m" ] || continue
        case "$name" in
            *WebContent*) web=$(echo "$web + $m" | bc) ;;
            *GPU*) gpu=$(echo "$gpu + $m" | bc) ;;
            *Networking*) net=$(echo "$net + $m" | bc) ;;
        esac
    done
    echo "$app $web $gpu $net $(echo "$app + $web + $gpu + $net" | bc)"
}

echo "# $label ($id), MB of physical footprint: app, WebContent, GPU, Networking, total"
i=1
while [ $i -le "$rounds" ]; do
    echo "$label idle $i: $(one idle)"
    echo "$label used $i: $(one used)"
    [ -n "$SHOT" ] && xcrun simctl io "$udid" screenshot "$SHOT-$label-$i.png" >/dev/null 2>&1
    i=$((i + 1))
done
xcrun simctl terminate "$udid" "$id" >/dev/null 2>&1 || true
