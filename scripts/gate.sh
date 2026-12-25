#!/usr/bin/env bash
# The full gate, the same on every machine. usage: bash scripts/gate.sh [python]
set -euo pipefail
cd "$(dirname "$0")/.."
python=${1:-python3}
# huacnlee/cargo replaces itself otherwise, and other projects share these machines.
export CARGO_FORK_AUTO_UPDATE=0
mkdir -p .nsh
at() { echo "== $1 $(date -u +%FT%TZ)"; }

at versions
git rev-parse HEAD
rustc --version
"$python" --version
cargo --version | tee .nsh/cargo.txt
grep -F huacnlee/cargo .nsh/cargo.txt > /dev/null
at tools
"$python" -m unittest discover -s tools -p "test_*.py"
at tokens
"$python" tools/tokens.py --check
at compose
"$python" tools/compose.py --check
at contrast
"$python" tools/contrast.py
at base
cargo check -p ely-nsh-base --no-default-features
at tree
cargo tree -p ely-nsh-base --no-default-features -e normal,build --target all > .nsh/base-tree.txt
found=0
grep -E 'syntect|bincode|onig' .nsh/base-tree.txt || found=$?
[ "$found" = 1 ]
at scale
ELY_SCALE=1.75 cargo check -p ely-nsh-base --no-default-features
for v in 0.8 3.5 abc; do
  if ELY_SCALE=$v cargo check -p ely-nsh-base --no-default-features 2> .nsh/scale.txt; then echo "ELY_SCALE=$v built"; exit 1; fi
  grep -q 'ELY_SCALE must be a number from 1 to 3' .nsh/scale.txt
done
at build
cargo build --workspace
at test
cargo test --workspace
at acceptance
"$python" tools/ci.py
at done
