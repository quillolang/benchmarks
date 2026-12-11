# Dioxus Calc

Quillo Calc (`quillo-app1/mobile/examples/calculator`) written again in Dioxus 0.7, to compare
what each puts on an iPhone: the size of the app and the memory it uses.

It is a full copy: keypad, decimal sums, the history dashboard, names, locks, tags, lists,
reminders with iOS notifications, the calendar and memos. It uses the same CSS and the same
`data-*` attributes, so one script can drive both apps.

## Results (2026-12-11)

### Size, arm64 release build for a real iPhone

|                 | Quillo Calc (0.8.29) | Dioxus Calc (0.7.10) |
|-----------------|---------------------:|---------------------:|
| `.app` folder   | 27.16 MB             | 2.95 MB              |
| binary inside   | 26.83 MB             | 2.83 MB              |
| zipped `.ipa`   | 12.10 MB             | 1.04 MB              |

Quillo's binary holds the whole language runtime (interpreter, JIT, database drivers, HTTP
server, TLS). Dioxus compiles only this app.

### Memory, iPhone 17 simulator, iOS 27, 5 alternating rounds

`footprint` physical footprint in MB, of the app's process and its WebKit processes.

| State                         | App | WebContent | GPU   | Networking | Total              |
|-------------------------------|----:|-----------:|------:|-----------:|-------------------:|
| Quillo, just opened           | 24  | 27         | 20    | 10         | 81                 |
| Dioxus, just opened           | 23  | 20         | 19–20 | 11         | 73–74              |
| Quillo, after the driven run  | 26  | 50–70      | 24    | 10         | 110–130 (median 129) |
| Dioxus, after the driven run  | 28  | 41–44      | 24    | 11–12      | 105–108 (median 105) |

The apps' own processes use about the same. The difference is in the web view's content
process, where Quillo runs its browser runtime and the page's logic, and Dioxus only applies
DOM edits sent from Rust.

### Memory, iPhone 17 Pro Max (real phone), 5 alternating rounds

"Memory" (physical footprint) in MB from an Instruments Activity Monitor recording, of the
app's process and the WebKit processes started after it. Both apps are the arm64 release
builds above, signed for development under benchmark ids.

| State                         | App   | WebContent | GPU   | Networking | Total                |
|-------------------------------|------:|-----------:|------:|-----------:|---------------------:|
| Quillo, just opened           | 14–16 | 37–39      | 12–17 | 5          | 67–76 (median 68.6)  |
| Dioxus, just opened           | 15–16 | 32–34      | 12–17 | 5          | 63–72 (median 63.4)  |
| Quillo, after the driven run  | 17–18 | 59–112     | 14    | 5          | 94–148 (median 132.5) |
| Dioxus, after the driven run  | 20    | 82–84      | 14    | 5–6        | 122–123 (median 122.6) |

Rounds, total MB after the driven run: Quillo 93.7, 142.6, 132.5, 148.3, 132.3; Dioxus 123.1,
122.8, 122.6, 121.8, 122.3. Dioxus is steady; Quillo's content process varies from round to
round (its first round was the lowest of all, 59 MB of WebContent), and its median is about
10 MB above Dioxus's. Just opened, Quillo is about 5 MB above.

## Build and measure

```sh
sh ios/build.sh                 # simulator app in ios/build/
sh ios/build.sh --run           # and install + launch on the booted simulator
sh ios/build.sh --device        # arm64 app for a phone
sh ios/build.sh --archive       # and an unsigned .ipa
sh measure.sh <udid> org.quillolang.bench.dioxuscalc dioxus 5
sh device-measure.sh <device udid> org.quillolang.bench.dioxuscalc DioxusCalc dioxus 5
cargo test                      # calc.rs unit tests
```

`measure.sh` launches the app with `--eval <js>`, which enters sums, opens the dashboard and
its views, and then reads `footprint -p` of the app and of the WebKit processes it started.
`device-measure.sh` does the same rounds on a connected iPhone (unlocked, a development-signed
build), reading memory from a 3 s `xctrace` Activity Monitor recording with `device-mem.py`.

## What differs from Quillo Calc

- **Built without `dx`.** `cargo build` and a bundle made by hand (Info.plist, icon, ad-hoc
  signature), the way Quillo's `mobile/ios/build.sh` does it. A `dx bundle` build may differ a
  little in size.
- **Marked as built with the iOS 26 SDK.** tao 0.34.8 has no UIScene lifecycle, and an app
  linked with the iOS 27 SDK without one is stopped at launch
  (`UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption`). `build.sh` rewrites the
  build version with `vtool`; `CALC_IOS_SDK=` turns that off.
- **Size-first release profile:** `opt-level = "z"`, LTO, one codegen unit, `panic = "abort"`,
  stripped. Quillo's binary is built for speed.
- **Decimals** are `rust_decimal`; Quillo has its own. A differential test of 1,674 lines of
  key presses gave the same output from both (`CALC_DIFF_IN` / `CALC_DIFF_OUT` in `calc.rs`).
- **Dates** are formatted as en-US in Rust (jiff), not by the web view's locale.
- **Notifications:** the reminder row and iOS's permission question were seen on the
  simulator. A delivered notification was not checked, since the simulator's Allow button
  cannot be pressed from a script.
