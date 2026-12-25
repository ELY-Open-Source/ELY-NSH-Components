#!/usr/bin/env bash
# A Debian or Ubuntu arm64 machine, from empty to a passed gate; a backup for when the machine in use is lost.
# The apt packages it names are brought up to date, and a rustup already there gets the pinned toolchain and cargo.
set -euo pipefail

cd "$(dirname "$0")/.."
if [ "$(uname -s)-$(uname -m)" != Linux-aarch64 ] || ! command -v apt-get > /dev/null || ! sudo -n true; then
  echo "machine-arm.sh: only for arm64 Debian or Ubuntu with passwordless sudo" >&2
  exit 1
fi
channel=1.100.1
fork=0.103.0-6
bin=$HOME/.cargo/bin
export CARGO_HOME=$HOME/.cargo RUSTUP_HOME=$HOME/.rustup
export PATH=$bin:$PATH LANG=C.UTF-8 RUSTUP_TOOLCHAIN=$channel CARGO_FORK_AUTO_UPDATE=0 CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-8}
mkdir -p .nsh
step='' started=''
now() { date -u +%FT%TZ; }
record() { [ -z "$step" ] || printf '%s\t%s\t%s\t%s\n' "$step" "$started" "$(now)" "$1" | tee -a .nsh/machine-arm.tsv; }
at() {
  record 0
  step=$1 started=$(now)
  echo "== $step $started"
}
trap 'record $?' EXIT
download() { # sha256, address, file
  curl -fsSL --retry 3 -o "$3" "$2"
  echo "$1  $3" | sha256sum -c -
}

stop() {
  echo "machine-arm.sh: $*; other projects may use it, so ask before it changes" >&2
  exit 1
}

at shared
if [ ! -e "$bin/rustup" ] && command -v rustup cargo rustc; then stop "Rust is here without $bin/rustup"; fi
if [ -e "$bin/rustup" ] && [ ! "$bin/cargo" -ef "$bin/rustup" ]; then
  version=$("$bin/cargo" --version)
  [[ $version == *"huacnlee/cargo $fork,"* ]] || stop "$bin/cargo is $version"
fi

at packages
sudo apt-get update -q
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -q build-essential pkg-config git curl ca-certificates

at python
# tools/ needs Python 3.12; Debian 12 has 3.11.
if [ ! -e .nsh/python/.3.14.11 ]; then
  rm -rf .nsh/python
  download 0d5e1d3b73331d78d11d2d8653f20fb6efb1ac2fac62845cd7fdd87dc2da2758 \
    https://github.com/astral-sh/python-build-standalone/releases/download/20261215/cpython-3.14.11%2B20261215-aarch64-unknown-linux-gnu-install_only_stripped.tar.gz .nsh/python.tar.gz
  tar -xzf .nsh/python.tar.gz -C .nsh
  touch .nsh/python/.3.14.11
fi

at rust
if [ ! -e "$bin/rustup" ]; then
  download a9c168dbea81a84671c6b7a5c1795cb0eb699020110d107ddfca427bd797e697 \
    https://static.rust-lang.org/rustup/archive/1.29.2/aarch64-unknown-linux-gnu/rustup-init .nsh/rustup-init
  chmod +x .nsh/rustup-init
  .nsh/rustup-init -y --no-modify-path --profile minimal --default-toolchain none
fi
"$bin/rustup" toolchain install "$channel" --profile minimal --no-self-update

at cargo
if [ "$bin/cargo" -ef "$bin/rustup" ]; then
  download 2b3d75ad820ff5968b0a817e7973ab2d94338662b6231d1746abf0edb4d53766 \
    "https://github.com/huacnlee/cargo/releases/download/v$fork/cargo-$fork-aarch64-unknown-linux-gnu.tar.gz" .nsh/cargo.tar.gz
  tar -xzf .nsh/cargo.tar.gz -C .nsh cargo
  "$bin/rustup" set auto-self-update disable
  cp .nsh/cargo "$bin/cargo.new"
  mv "$bin/cargo.new" "$bin/cargo"
fi
"$bin/cargo" --version | grep -F "huacnlee/cargo $fork,"

at gate
bash scripts/gate.sh "$PWD/.nsh/python/bin/python3"
