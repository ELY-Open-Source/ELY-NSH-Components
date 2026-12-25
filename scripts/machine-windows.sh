#!/usr/bin/env bash
# A Windows x64 machine with Git and Python, from no compiler to a passed gate; a backup for when the machine in use is lost.
# A rustup already in C:\ely gets the pinned toolchain and cargo.
set -euo pipefail

cd "$(dirname "$0")/.."
if [[ $(uname -s)-$(uname -m) != MINGW*-x86_64 ]] ||
  ! powershell -NoProfile -Command 'if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { exit 1 }' ||
  ! python -c 'import sys; sys.exit(sys.version_info < (3, 12))'; then
  echo "machine-windows.sh: only for Windows x64, from Git Bash, as an administrator, with Python 3.12 or later" >&2
  exit 1
fi
channel=1.100.1
fork=0.103.0-5
bin=/c/ely/cargo/bin
export CARGO_HOME='C:\ely\cargo' RUSTUP_HOME='C:\ely\rustup' PATH=$bin:$PATH
export RUSTUP_TOOLCHAIN=$channel CARGO_FORK_AUTO_UPDATE=0 CARGO_BUILD_JOBS=4
mkdir -p .nsh
step='' started=''
now() { date -u +%FT%TZ; }
record() { [ -z "$step" ] || printf '%s\t%s\t%s\t%s\n' "$step" "$started" "$(now)" "$1" | tee -a .nsh/machine-windows.tsv; }
at() {
  record 0
  step=$1 started=$(now)
  echo "== $step $started"
}
trap 'record $?' EXIT
download() { # sha256, address, file; a new Windows lacks the roots, so Git's are read
  SSL_CERT_FILE=$(cygpath -w /usr/ssl/certs/ca-bundle.crt) python -I - "$2" "$3" <<'PY'
import sys, urllib.request

with urllib.request.urlopen(sys.argv[1], timeout=120) as reply, open(sys.argv[2], "wb") as file:
    file.write(reply.read())
PY
  echo "$1 *$3" | sha256sum -c -
}

stop() {
  echo "machine-windows.sh: $*; other projects may use it, so ask before it changes" >&2
  exit 1
}

at shared
parts=Microsoft.VisualStudio.Component.VC.Tools.x86.x64,Microsoft.VisualStudio.Component.Windows11SDK.26100
vswhere='/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe'
studio() { # what vswhere is asked for: the folder, or nothing
  [ ! -x "$vswhere" ] || "$vswhere" -products '*' -version '[17.0,18.0)' "$@" -property installationPath
}
found=$(studio -requires ${parts//,/ })
partial=$(studio)
[ -n "$found" ] || [ -z "$partial" ] || stop "$partial lacks one of $parts"
if [ ! -e "$bin/rustup.exe" ] && command -v rustup cargo rustc; then stop "Rust is here without $bin/rustup.exe"; fi
if [ -e "$bin/rustup.exe" ] && [ ! "$bin/cargo.exe" -ef "$bin/rustup.exe" ]; then
  version=$("$bin/cargo.exe" --version)
  [[ $version == *"huacnlee/cargo $fork,"* ]] || stop "$bin/cargo.exe is $version"
fi

at compiler
if [ -z "$found" ]; then
  mkdir -p .nsh/vs
  powershell -NoProfile -File scripts/machine-windows.ps1 -Folder "$(cygpath -w "$PWD/.nsh/vs")" -Parts "$parts"
  found=$(studio -requires ${parts//,/ })
  [ -n "$found" ]
fi
echo "$found"

at rust
if [ ! -e "$bin/rustup.exe" ]; then
  download 0dc87b5146cae6cc2f7dd73ba0c44d5937cdbb50b3937d6a5bb3b9a8f303876b \
    https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-pc-windows-msvc/rustup-init.exe .nsh/rustup-init.exe
  .nsh/rustup-init.exe -y --no-modify-path --profile minimal --default-toolchain none
fi
"$bin/rustup.exe" toolchain install "$channel" --profile minimal --no-self-update

at cargo
if [ "$bin/cargo.exe" -ef "$bin/rustup.exe" ]; then
  download dd65d7ee5bd88419b8b734da3c17ba27867b012e033bb479c37989edec83934b \
    "https://github.com/huacnlee/cargo/releases/download/v$fork/cargo-$fork-x86_64-pc-windows-msvc.zip" .nsh/cargo.zip
  python -I -m zipfile -e .nsh/cargo.zip .nsh/cargo
  "$bin/rustup.exe" set auto-self-update disable
  # rustup's cargo.exe is a link to rustup.exe, so it is replaced by a rename and not written over.
  cp .nsh/cargo/cargo.exe "$bin/cargo.new.exe"
  mv -f "$bin/cargo.new.exe" "$bin/cargo.exe"
fi
"$bin/cargo.exe" --version | grep -F "huacnlee/cargo $fork,"

at gate
bash scripts/gate.sh python
