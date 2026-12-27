#!/bin/bash
# The app tests on the Mac: App.test.tsx on macos, ios and android, App.wide.test.tsx on macos; an emulator and adb server of its own.
set -euo pipefail
cd "$(dirname "$0")/.."
adb_port=5039 port=5640
# One run at a time on this machine, whichever checkout it starts from: they share the ports. A second one exits with 75.
case $(ps -o comm= -p $PPID) in
  *lockf) ;;
  *) exec /usr/bin/lockf -k -t 0 /tmp/ely-nsh-ui-$adb_port.lock bash scripts/mac_ui.sh ;;
esac
unset SDKROOT CPATH LIBRARY_PATH # a macOS SDK from the caller breaks the iOS link
unset "${!ADB_@}" "${!ANDROID_@}" # the caller's would win over the port below
export ANDROID_HOME=$HOME/Library/Android/sdk JAVA_HOME=/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home
# ADB_USB=0: a server started with it never opens USB, so other projects keep their phones.
export ANDROID_ADB_SERVER_PORT=$adb_port ADB_USB=0 ANDROID_AVD_HOME=$PWD/.nsh/avd PATH=$HOME/Library/Android/sdk/platform-tools:$PATH
export CARGO_FORK_AUTO_UPDATE=0 RUSTUP_AUTO_INSTALL=0
d=.nsh/ui serial=emulator-$port server='' emulator='' failed=0
adb() { timeout 60 "$ANDROID_HOME/platform-tools/adb" "$@"; }

cleanup() {
  local code=$? pid
  trap - EXIT
  trap '' HUP INT TERM
  [ $failed = 0 ] || code=1
  for pid in $emulator $server; do
    kill "$pid" || code=1
    wait "$pid" || true # the signal's own exit code
  done
  # A client starts a server by itself when it finds none, so one may have come after ours went.
  if [ -n "$server" ]; then free $adb_port || code=1; fi
  rm -rf "$ANDROID_AVD_HOME" || code=1
  cat $d/steps.tsv || code=1
  echo $code >$d/finished || code=1
  exit $code
}
# Functions run through `step` return their failures themselves: `set -e` is off inside a condition.
step() { # name, command: records it, and a failure fails the run
  local name=$1 start end code=0
  shift
  start=$(date -u +%FT%TZ) || { failed=1; return 1; }
  "$@" >"$d/$name.log" 2>&1 || code=$?
  end=$(date -u +%FT%TZ) || code=1
  printf '%s\t%s\t%s\t%s\n' "$name" "$start" "$end" $code >>$d/steps.tsv || code=1
  [ $code = 0 ] || failed=1
  return $code
}
free() { # ports: whatever listens on them is not this run's, and is left alone
  local taken code
  for taken in "$@"; do
    code=0
    nc -z 127.0.0.1 "$taken" || code=$?
    [ $code = 1 ] || { echo "port $taken is in use, or nc failed ($code)"; return 1; }
  done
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
alive() { # pid, until when
  kill -0 "$1" || { echo "process $1 has gone"; return 1; }
  [ $SECONDS -lt "$2" ] || { echo "out of time"; return 1; }
}
listens() { # pid, port: waits until this very process listens there
  local end=$((SECONDS + 60))
  until lsof -nP -a -p "$1" -iTCP:"$2" -sTCP:LISTEN; do
    alive "$1" $end || return 1
    sleep 1
  done
}
only() { # what `adb devices` may list, in any state
  local listed rest
  listed=$(adb devices) || return 1
  echo "$listed"
  rest=$(echo "$listed" | awk 'found && NF; /^List of devices attached/ { found = 1 } END { exit !found }') || return 1
  [ "$rest" = "$1" ] || { echo "adb lists something else than '$1'"; return 1; }
}
avd() { echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n ely_api35_mac -k "system-images;android-35;google_apis;arm64-v8a" -d pixel_8_pro; }
boot() {
  local end=$((SECONDS + 360))
  until [ "$(adb -s $serial shell getprop sys.boot_completed)" = 1 ]; do
    alive "$emulator" $end || return 1
    sleep 1
  done
  # Android at times leaves the route to 10.0.2.2, where the tests listen, out of the table its apps use; the main one has it.
  adb -s $serial root && adb -s $serial wait-for-device shell 'ip rule add to 10.0.2.2 lookup main pref 5000' &&
    adb -s $serial unroot && adb -s $serial wait-for-device || return 1
  until adb -s $serial shell ping -c1 -W1 10.0.2.2; do
    alive "$emulator" $end || return 1
    sleep 1
  done
  alive "$emulator" $end
}

mkdir -p $d
trap cleanup EXIT
trap 'exit 143' HUP INT TERM
rm -rf ${d:?}/* "$ANDROID_AVD_HOME"
mkdir -p "$ANDROID_AVD_HOME"
{ git rev-parse HEAD; git status --short; nsh --version; rustc --version; cargo --version; } >$d/commit
step ports free $adb_port $port $((port + 1))
step quiet quiet
# One target's failure is recorded by `step` and does not keep the others from running.
step macos nsh test App.test.tsx --target macos || true
step macos-wide nsh test App.wide.test.tsx --target macos || true
step ios nsh test App.test.tsx --target ios --device "iPhone 17" --headless || true

step avd avd
step ports-again free $adb_port $port $((port + 1))
"$ANDROID_HOME/platform-tools/adb" server nodaemon >$d/adb.log 2>&1 &
server=$!
step adb listens $server $adb_port
step empty only ''
"$ANDROID_HOME/emulator/emulator" -avd ely_api35_mac -port $port -no-window -no-snapshot -no-audio -no-boot-anim >$d/emulator.log 2>&1 &
emulator=$!
step emulator listens $emulator $port
step boot boot
step alone only "$serial"$'\t'device
step android nsh test App.test.tsx --target android --device $serial
