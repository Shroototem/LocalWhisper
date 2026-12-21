#!/bin/sh
# Builds localwhisper.exe for 64-bit Windows on this Linux PC and puts it in this folder.
# The compilers are downloaded once, about 240 MB, into one folder that can be deleted any time.
set -e
cd "$(dirname "$0")"
tools="${LOCALWHISPER_WINDOWS_TOOLS:-$HOME/.cache/localwhisper/windows-tools}"
target=x86_64-pc-windows-gnullvm
rust=1.100.1
mingw=20261215

# Name, address and checksum.
get() {
    [ -e "$tools/$1.done" ] && return
    echo "Downloading $1..."
    mkdir -p "$tools/new"
    curl -fL --progress-bar -o "$tools/new/$1" "$2"
    echo "$3  $tools/new/$1" | sha256sum -c --quiet
    mkdir -p "$tools/new/$1.d"
    tar -xf "$tools/new/$1" -C "$tools/new/$1.d" --strip-components=1
    if [ -e "$tools/new/$1.d/install.sh" ]; then
        "$tools/new/$1.d/install.sh" --prefix="$tools/rust" --disable-ldconfig >/dev/null
    else
        rm -rf "$tools/llvm-mingw"
        mv "$tools/new/$1.d" "$tools/llvm-mingw"
    fi
    rm -rf "$tools/new"
    touch "$tools/$1.done"
}
from=https://static.rust-lang.org/dist
get rustc-$rust.tar.xz $from/rustc-$rust-x86_64-unknown-linux-gnu.tar.xz \
    e8e8f0a79da23a7526aea34f2da59e96ea8f51e4ef5e5a3831f71f41e63a495e
get cargo-$rust.tar.xz $from/cargo-$rust-x86_64-unknown-linux-gnu.tar.xz \
    f0a81f7ea2e3238e85fadb3b9f5bc03111ed368697a04dd350567f6ed836d638
get rust-std-linux-$rust.tar.xz $from/rust-std-$rust-x86_64-unknown-linux-gnu.tar.xz \
    27c6ff8ce7d6a968dc98c74e0c214a92a1e7b61d7c2b027189040bc649a4bdc1
get rust-std-windows-$rust.tar.xz $from/rust-std-$rust-x86_64-pc-windows-gnullvm.tar.xz \
    3bb7db0c0ccd10dd6f4c4f15929d0a0f7552e6972a3957121c3252d69369d3d7
get llvm-mingw-$mingw.tar.xz \
    https://github.com/mstorsjo/llvm-mingw/releases/download/$mingw/llvm-mingw-$mingw-ucrt-ubuntu-22.04-x86_64.tar.xz \
    7f4e94c4c3a22644d55d161c15c3c0cb4aae2373a83af87e460bb8c0af7058be

export PATH="$tools/rust/bin:$tools/llvm-mingw/bin:$PATH"
# The C++ library goes into the program, see vendor/llama-cpp-sys-2/build.rs.
export CXXSTDLIB_x86_64_pc_windows_gnullvm=
export BINDGEN_EXTRA_CLANG_ARGS_x86_64_pc_windows_gnullvm="--target=x86_64-w64-mingw32 --sysroot=$tools/llvm-mingw/x86_64-w64-mingw32"
# Only with what the rest of the PC leaves over, and on half of its threads.
threads=$((($(nproc) + 1) / 2))
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$threads}"
export CMAKE_BUILD_PARALLEL_LEVEL="${CMAKE_BUILD_PARALLEL_LEVEL:-$threads}"
build() {
    nice -n 19 ionice -c 3 chrt --idle 0 "$tools/rust/bin/cargo" "$@" --target "$target"
}
# For work on the program: `./build-windows.sh build` and the like.
if [ $# -gt 0 ]; then
    build "$@"
    exit
fi
build build --release
install -m 755 "target/$target/release/localwhisper.exe" .
echo "Built localwhisper.exe. Copy it into a folder of its own on the Windows PC and start it there."
