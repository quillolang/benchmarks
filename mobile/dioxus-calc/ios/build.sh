#!/bin/sh
# Builds Dioxus Calc as an iOS app, the way quillo's mobile/ios/build.sh builds Quillo Calc:
# no Xcode project, cargo for the program, an Info.plist, the icon through actool, codesign.
#
#   ios/build.sh                 for the simulator
#   ios/build.sh --run           ... and open it on the booted iPhone simulator
#   ios/build.sh --device        for iPhones (arm64), unsigned unless the two variables are set
#   ios/build.sh --archive       ... and an .ipa (build/Dioxus-Calc-<version>.ipa)
#
# A device build is signed when these are set (as for Quillo Calc):
#   CALC_IOS_IDENTITY   the certificate, as `security find-identity -v -p codesigning` names it
#   CALC_IOS_PROFILE    the provisioning profile (.mobileprovision) for the app's id
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
run=""; device=""; archive=""
for a in "$@"; do
    case "$a" in
        --run) run=1 ;;
        --device) device=1 ;;
        --archive) device=1; archive=1 ;;
        *) echo "build.sh: unknown option $a" >&2; exit 2 ;;
    esac
done
APP_NAME="Dioxus Calc"; APP_ID="${CALC_IOS_ID:-org.quillolang.bench.dioxuscalc}"; APP_VERSION="1.0.0"; APP_BUILD="1"

export IPHONEOS_DEPLOYMENT_TARGET=17.0
if [ -n "$device" ]; then
    target=aarch64-apple-ios; sdkname=iphoneos; platform=iPhoneOS
else
    target=aarch64-apple-ios-sim; sdkname=iphonesimulator; platform=iPhoneSimulator
fi
echo "== $APP_NAME ($APP_ID) $APP_VERSION ($APP_BUILD), for $target"
(cd "$root" && cargo build --release --target $target --features mobile)

build="$here/build/$sdkname"
out="$build/DioxusCalc.app"
rm -rf "$build"; mkdir -p "$out"
cp "$root/target/$target/release/dioxus-calc" "$out/DioxusCalc"
[ -n "$device" ] && xcrun strip -x "$out/DioxusCalc"
# Dioxus 0.7.10's window library (tao 0.34.8) does not adopt the scene life cycle, and iOS 27
# ends an app linked with the iOS 27 SDK that does not (EXC_BREAKPOINT in
# UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption, seen 2026-12-11). The binary
# is marked as linked with the iOS 26 SDK, as a build by Xcode 26 would be, which iOS 27
# still runs the old way. CALC_IOS_SDK= (empty) leaves the SDK's own version.
sdkmark="${CALC_IOS_SDK-26.0}"
if [ -n "$sdkmark" ]; then
    vplat=iossim; [ -n "$device" ] && vplat=ios
    xcrun vtool -set-build-version $vplat 17.0 "$sdkmark" -replace -output "$out/DioxusCalc" "$out/DioxusCalc" 2>/dev/null
fi

plist="$out/Info.plist"
cp "$here/Info.plist" "$plist"
plutil -replace CFBundleIdentifier -string "$APP_ID" "$plist"
plutil -replace CFBundleName -string "$APP_NAME" "$plist"
plutil -replace CFBundleDisplayName -string "$APP_NAME" "$plist"
plutil -replace CFBundleShortVersionString -string "$APP_VERSION" "$plist"
plutil -replace CFBundleVersion -string "$APP_BUILD" "$plist"
plutil -replace CFBundleSupportedPlatforms -json "[\"$platform\"]" "$plist"

# The icon: an asset catalog of one 1024-point image, compiled by actool.
xc="$build/Assets.xcassets"
mkdir -p "$xc/AppIcon.appiconset"
cp "$here/icon.png" "$xc/AppIcon.appiconset/icon.png"
printf '{"images":[{"filename":"icon.png","idiom":"universal","platform":"ios","size":"1024x1024"}],"info":{"author":"xcode","version":1}}' > "$xc/AppIcon.appiconset/Contents.json"
printf '{"info":{"author":"xcode","version":1}}' > "$xc/Contents.json"
xcrun actool "$xc" --compile "$out" --platform $sdkname --minimum-deployment-target 17.0 \
    --app-icon AppIcon --target-device iphone --target-device ipad \
    --output-partial-info-plist "$build/icon.plist" --output-format human-readable-text --errors >/dev/null
/usr/libexec/PlistBuddy -c "Merge $build/icon.plist" "$plist" >/dev/null

if [ -n "$device" ]; then
    plutil -replace LSRequiresIPhoneOS -bool YES "$plist"
    plutil -replace UIRequiredDeviceCapabilities -json '["arm64"]' "$plist"
fi
plutil -lint "$plist" >/dev/null

signed=""
if [ -n "$device" ] && [ -n "$CALC_IOS_IDENTITY" ] && [ -n "$CALC_IOS_PROFILE" ]; then
    security cms -D -i "$CALC_IOS_PROFILE" > "$build/profile.plist"
    /usr/libexec/PlistBuddy -x -c 'Print :Entitlements' "$build/profile.plist" > "$build/entitlements.plist"
    cp "$CALC_IOS_PROFILE" "$out/embedded.mobileprovision"
    codesign --force --timestamp --sign "$CALC_IOS_IDENTITY" --entitlements "$build/entitlements.plist" "$out"
    codesign --verify --strict "$out"
    signed=1
    echo "   signed by $CALC_IOS_IDENTITY"
else
    codesign --force --sign - "$out" >/dev/null
    [ -n "$device" ] && echo "   not signed for devices: set CALC_IOS_IDENTITY and CALC_IOS_PROFILE"
fi
echo "   $out ($(du -sh "$out" | cut -f1))"

if [ -n "$archive" ]; then
    suffix=""; [ -n "$signed" ] || suffix="-unsigned"
    ipa="$here/build/Dioxus-Calc-$APP_VERSION$suffix.ipa"
    rm -rf "$build/Payload" "$ipa"; mkdir -p "$build/Payload"
    cp -R "$out" "$build/Payload/"
    (cd "$build" && zip -qry "$ipa" Payload)
    rm -rf "$build/Payload"
    echo "== $ipa ($(du -h "$ipa" | cut -f1))"
fi

if [ -n "$run" ] && [ -z "$device" ]; then
    xcrun simctl install booted "$out"
    xcrun simctl launch booted "$APP_ID"
fi
