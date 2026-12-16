#!/bin/sh
# Builds LocalWhisper and puts the program in this folder.
set -e
cd "$(dirname "$0")"
cargo build --release
# It has to start on systems with glibc 2.35 and GCC 12's libstdc++ (Ubuntu 22.04).
newest() {
    { objdump -T target/release/localwhisper | grep -o "$1_[0-9.]*"; echo "$1_$2"; } | sort -Vu | tail -1
}
for limit in "GLIBC 2.35" "GLIBCXX 3.4.30" "CXXABI 1.3.13"; do
    set -- $limit
    if [ "$(newest "$1" "$2")" != "$1_$2" ]; then
        echo "Not installed: this needs $(newest "$1" "$2"), but $1_$2 is the limit."
        echo "Add a stand-in for what is listed here to src/old_systems.cpp:"
        objdump -T target/release/localwhisper | grep "$(newest "$1" "$2")"
        exit 1
    fi
done
install -m 755 target/release/localwhisper .
echo "Built. Start it with ./localwhisper"
