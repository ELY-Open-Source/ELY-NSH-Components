#!/bin/bash
# The app tests on the Mac: App.test.tsx on macos, ios and android, App.wide.test.tsx on macos; an emulator and adb server of its own.
set -u
cd "$(dirname "$0")/.."
unset SDKROOT CPATH LIBRARY_PATH # a macOS SDK from the caller breaks the iOS link
export ANDROID_HOME=$HOME/Library/Android/sdk JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
export ANDROID_ADB_SERVER_PORT=5039 ANDROID_AVD_HOME=$PWD/.nsh/avd PATH=$HOME/Library/Android/sdk/platform-tools:$PATH
export CARGO_FORK_AUTO_UPDATE=0 RUSTUP_AUTO_INSTALL=0
d=.nsh/ui; rm -rf $d "$ANDROID_AVD_HOME"; mkdir -p $d "$ANDROID_AVD_HOME"
serial=emulator-5640 emulator= failed=0
cleanup() { [ -z "$emulator" ] || { kill $emulator; wait $emulator; }; adb kill-server; rm -rf "$ANDROID_AVD_HOME"; echo $failed >$d/finished; }
trap cleanup EXIT
step() { local n=$1 s=$(date -u +%FT%TZ) c; shift; "$@" >$d/$n.log 2>&1; c=$?; printf '%s\t%s\t%s\t%s\n' "$n" "$s" "$(date -u +%FT%TZ)" $c >>$d/steps.tsv; [ $c = 0 ] || failed=1; return $c; }
avd() { echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n ely_api35_mac -k "system-images;android-35;google_apis;arm64-v8a" -d pixel_8_pro; }
boot() {
  local end=$((SECONDS + 300))
  until [ "$(adb -s $serial shell getprop sys.boot_completed 2>/dev/null)" = 1 ]; do
    kill -0 $emulator && [ $SECONDS -lt $end ] || { echo "the emulator did not start"; return 1; }
    sleep 1
  done
  adb -s $serial root && adb -s $serial wait-for-device shell 'ip rule add to 10.0.2.2 lookup main pref 5000' && adb -s $serial unroot
  adb -s $serial wait-for-device
  until adb -s $serial shell ping -c1 -W1 10.0.2.2; do [ $SECONDS -lt $((end + 60)) ] || { echo "no network"; return 1; }; sleep 1; done
  adb devices
}
quiet() { # the machine is shared: start once its load falls below 30, or give up after two hours
  local end=$((SECONDS + 7200))
  until sysctl -n vm.loadavg | awk '{ exit !($2 < 30) }'; do [ $SECONDS -lt $end ] || { uptime; return 1; }; sleep 20; done
  uptime
}
step quiet quiet || exit 1
git rev-parse HEAD >$d/commit; nsh --version >>$d/commit
if step avd avd; then
  adb start-server
  "$ANDROID_HOME/emulator/emulator" -avd ely_api35_mac -port 5640 -no-window -no-snapshot -no-audio -no-boot-anim >$d/emulator.log 2>&1 &
  emulator=$!
fi
step macos nsh test App.test.tsx --target macos
step macos-wide nsh test App.wide.test.tsx --target macos
step ios nsh test App.test.tsx --target ios --device "iPhone 17" --headless
[ -n "$emulator" ] && step boot boot && step android nsh test App.test.tsx --target android --device $serial
cat $d/steps.tsv
exit $failed
