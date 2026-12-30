#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
mkdir -p target
python3 -m pip install --no-cache-dir --only-binary=:all: --no-deps --target "$PWD/target/export-sdk" ziglang==0.14.1
target/export-sdk/ziglang/zig version
