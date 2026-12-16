#!/bin/sh
# Builds WhisperSTT and puts the program in this folder.
set -e
cd "$(dirname "$0")"
cargo build --release
install -m 755 target/release/whisperstt .
echo "Built. Start it with ./whisperstt"
