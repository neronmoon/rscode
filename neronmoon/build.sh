#!/bin/bash
# neronmoon: quick local build of the native app; puts the binary into ~/.local/opt/rscode-dev (a copy of /usr/lib/rscode).
set -euo pipefail
cd "$(dirname "$0")/../native"
export PATH=$HOME/.local/opt/zig-0.17.1:$PATH CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=false CARGO_BUILD_JOBS=6
cargo build --release -p app --locked "$@"
dev=$HOME/.local/opt/rscode-dev
[ -d "$dev" ] || cp -a /usr/lib/rscode "$dev"
cp target/release/rscode "$dev/rscode"
echo "$dev/rscode"
