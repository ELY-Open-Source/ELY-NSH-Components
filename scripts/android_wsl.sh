#!/bin/bash
# Runs a command in WSL beside an Android emulator, as root: `wsl.exe -d Ubuntu-26.04 -u root -- bash scripts/android_wsl.sh <command>`.
# WSL mirrors Windows' localhost, where adb serves the USB phones of other projects: everything here has a network of its own.
set -eu
if [ "$(id -u)" = 0 ]; then
  user=$(stat -c %U "$0")
  [ "$user" != root ] || { echo "$0 belongs to root: the emulator runs as its owner"; exit 1; }
  export OUTER_NET=$(readlink /proc/self/ns/net)
  export HOME=$(getent passwd "$user" | cut -d: -f6)
  ids="--reuid=$(id -u "$user") --regid=$(id -g "$user") --groups=$(id -g "$user"),$(getent group kvm | cut -d: -f3)"
  exec unshare --net --pid --fork --mount-proc --kill-child bash -c 'ip link set lo up; ids=$1; shift; exec setpriv $ids bash "$@"' - "$ids" "$0" "$@"
fi
# Past here adb runs: only as the first process of the namespaces made above.
if [ $$ != 1 ] || [ "${OUTER_NET:-}" = "" ] || [ "$OUTER_NET" = "$(readlink /proc/self/ns/net)" ]; then echo "run it as root (wsl.exe -u root): it is not isolated"; exit 1; fi

export ANDROID_HOME=$HOME/Android/Sdk JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64 ANDROID_ADB_SERVER_PORT=5039
export PATH=$HOME/.local/bin:$HOME/.cargo/bin:$ANDROID_HOME/platform-tools:$PATH CARGO_NET_OFFLINE=true CARGO_FORK_AUTO_UPDATE=0
# A device that drops out must end the run, not hold it.
adb() { timeout 60 "$ANDROID_HOME/platform-tools/adb" "$@"; }
cd "$(dirname "$0")/.."
mkdir -p .nsh
exec 9> .nsh/android-wsl.lock
flock -n 9 || { echo "another run has the emulator"; exit 1; }

# A new device for every run: one killed with a run keeps locks and half-written apps.
export ANDROID_AVD_HOME=$PWD/.nsh/avd
rm -rf "$ANDROID_AVD_HOME"
mkdir "$ANDROID_AVD_HOME"
emulator=
cleanup() {
  status=$?
  if [ -n "$emulator" ]; then kill -9 $emulator 2> /dev/null || true; wait $emulator 2> /dev/null || true; fi
  rm -rf "$ANDROID_AVD_HOME" || true
  exit $status
}
trap cleanup EXIT
echo no | "$ANDROID_HOME/cmdline-tools/latest/bin/avdmanager" create avd -n ely_api35_x86_64 -k "system-images;android-35;google_apis;x86_64" -d pixel_8_pro > /dev/null
adb start-server
"$ANDROID_HOME/emulator/emulator" -avd ely_api35_x86_64 -no-window -no-snapshot -no-audio -no-boot-anim -gpu swiftshader_indirect > .nsh/emulator.log 2>&1 9>&- &
emulator=$!
until [ "$(adb shell getprop sys.boot_completed 2> /dev/null)" = 1 ]; do
  if ! kill -0 $emulator 2> /dev/null || [ $SECONDS -gt 300 ]; then tail -5 .nsh/emulator.log; echo "the emulator did not start"; exit 1; fi
  sleep 1
done
# Android at times leaves the route to 10.0.2.2, where the tests listen, out of the table its apps use; the main one has it.
adb root
adb wait-for-device shell 'ip rule add to 10.0.2.2 lookup main pref 5000'
adb unroot
adb wait-for-device
until adb shell ping -c1 -W1 10.0.2.2 > /dev/null 2>&1; do
  if [ $SECONDS -gt 360 ]; then echo "the emulator has no network"; exit 1; fi
  sleep 1
done
adb devices
adb shell wm size
"$@"
