#!/bin/bash
# The app tests on the Mac: App.test.tsx on macos, ios and android, App.wide.test.tsx on macos; an emulator and adb server of its own.
set -euo pipefail
cd "$(dirname "$0")/.."
unset SDKROOT CPATH LIBRARY_PATH # a macOS SDK from the caller breaks the iOS link
export ANDROID_HOME=$HOME/Library/Android/sdk JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
export ANDROID_ADB_SERVER_PORT=5039 ANDROID_AVD_HOME=$PWD/.nsh/avd PATH=$HOME/Library/Android/sdk/platform-tools:$PATH
export CARGO_FORK_AUTO_UPDATE=0 RUSTUP_AUTO_INSTALL=0
d=.nsh/ui port=5640
serial=emulator-$port emulator='' failed=0
adb() { timeout 60 "$ANDROID_HOME/platform-tools/adb" "$@"; }

# Whatever listens on these ports is another project's or another run's: nothing is touched before they are known to be free.
for taken in $ANDROID_ADB_SERVER_PORT $port $((port + 1)); do
  code=0
  nc -z 127.0.0.1 "$taken" || code=$?
  [ $code = 1 ] || { echo "port $taken is in use, or nc failed ($code)"; exit 1; }
done
adb start-server # held until the end, so it also keeps a second run out
cleanup() {
  local code=$?
  trap - EXIT
  [ $failed = 0 ] || code=1
  if [ -n "$emulator" ]; then
    kill "$emulator" || code=1
    wait "$emulator" || true # the signal's own exit code
  fi
  adb kill-server || code=1
  rm -rf "$ANDROID_AVD_HOME" || code=1
  echo $code >$d/finished || code=1
  exit $code
}
trap cleanup EXIT
trap 'exit 143' HUP INT TERM
rm -rf $d "$ANDROID_AVD_HOME"
mkdir -p $d "$ANDROID_AVD_HOME"

step() { # name, command: records it, and a failure fails the run
  local name=$1 start code=0
  shift
  start=$(date -u +%FT%TZ)
  "$@" >"$d/$name.log" 2>&1 || code=$?
  printf '%s\t%s\t%s\t%s\n' "$name" "$start" "$(date -u +%FT%TZ)" $code >>$d/steps.tsv || code=1
  [ $code = 0 ] || failed=1
  return $code
}
quiet() { # the machine is shared: start once its load falls below 30, or give up after two hours
  local end=$((SECONDS + 7200)) load
  while :; do
    load=$(sysctl -n vm.loadavg | awk '{ print int($2) }') || return 1
    [ -n "$load" ] || return 1
    echo "load $load"
    [ "$load" -ge 30 ] || return 0
    [ $SECONDS -lt $end ] || return 1
    sleep 20
  done
}
phones() { # a server of its own still claims idle USB phones, which other projects use
  local listed
  listed=$(adb devices -l) || return 1
  echo "$listed"
  case $listed in *usb:*) echo "a USB phone is attached"; return 1 ;; esac
}
avd() { echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n ely_api35_mac -k "system-images;android-35;google_apis;arm64-v8a" -d pixel_8_pro; }
alive() { # until when
  kill -0 "$emulator" || { echo "the emulator has gone"; return 1; }
  [ $SECONDS -lt "$1" ] || { echo "out of time"; return 1; }
}
boot() {
  local end=$((SECONDS + 360))
  until [ "$(adb -s $serial shell getprop sys.boot_completed)" = 1 ]; do
    alive $end || return 1
    sleep 1
  done
  alive $end || return 1
  # Android at times leaves the route to 10.0.2.2, where the tests listen, out of the table its apps use; the main one has it.
  adb -s $serial root && adb -s $serial wait-for-device shell 'ip rule add to 10.0.2.2 lookup main pref 5000' &&
    adb -s $serial unroot && adb -s $serial wait-for-device || return 1
  until adb -s $serial shell ping -c1 -W1 10.0.2.2; do
    alive $end || return 1
    sleep 1
  done
  alive $end
}

step quiet quiet
{ git rev-parse HEAD; nsh --version; } >$d/commit
step phones phones
if step avd avd; then
  "$ANDROID_HOME/emulator/emulator" -avd ely_api35_mac -port $port -no-window -no-snapshot -no-audio -no-boot-anim >$d/emulator.log 2>&1 &
  emulator=$!
fi
# One target's failure is recorded by `step` and does not keep the others from running.
step macos nsh test App.test.tsx --target macos || true
step macos-wide nsh test App.wide.test.tsx --target macos || true
step ios nsh test App.test.tsx --target ios --device "iPhone 17" --headless || true
if [ -n "$emulator" ] && step boot boot; then
  step android nsh test App.test.tsx --target android --device $serial || true
fi
cat $d/steps.tsv
