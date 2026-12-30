#!/bin/bash
set -euo pipefail
mkdir -p target/v013
export CELER_ZIG="$PWD/target/export-sdk/ziglang/zig" ZIG_GLOBAL_CACHE_DIR="$PWD/target/export-cache"
export CARGO_PKG_VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
OUT_DIR=$(cargo build --release --offline --message-format=json | python3 -c 'import json,sys;print([x["out_dir"] for x in map(json.loads,sys.stdin) if "out_dir" in x][0])')
export OUT_DIR
for os in ${PLATFORMS:-linux windows}; do
 target=x86_64-unknown-linux-gnu
 zig=x86_64-linux-gnu.2.31
 ext=""
 if [ "$os" = windows ]; then target=x86_64-pc-windows-gnu; zig=x86_64-windows-gnu; ext=.exe; fi
 dir="$PWD/target/v013"
 printf '#!/bin/bash\nexec "$CELER_ZIG" cc -target %s "$@"\n' "$zig" >"$dir/link-$os"
 if [ "$os" = windows ]; then cp scripts/zig-windows.sh "$dir/link-$os"; fi
 chmod +x "$dir/link-$os"
 rustc --edition 2021 -C opt-level=3 -C strip=symbols -C linker="$dir/link-$os" --target "$target" compiler/src/main.rs -o "$dir/celer$ext" >"$dir/$os.log" 2>&1 || { tail -c 1200 "$dir/$os.log"; exit 1; }
done
