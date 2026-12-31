#!/usr/bin/env sh
# 使い方: run-qemu.sh <カーネルの ELF>
# cargo の runner から呼ばれると、ビルドしたカーネルのパスが引数に付く。
set -e
here=$(cd "$(dirname "$0")" && pwd)
img="$here/bios.img"
# cargo は相対パスで渡してくるので、mkimage へ移る前に絶対パスにしておく
kernel=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
# 外側の cargo run が渡す RUSTUP_TOOLCHAIN（1.98.1）と関連する変数を外し、mkimage の rust-toolchain.toml（nightly）を効かせる
(cd "$here/mkimage" && env -u RUSTUP_TOOLCHAIN -u RUSTUP_TOOLCHAIN_SOURCE -u CARGO cargo run --release --locked --quiet -- "$kernel" "$img")
exec qemu-system-x86_64 \
  -drive format=raw,file="$img" \
  -serial stdio -display none \
  -device isa-debug-exit,iobase=0xf4,iosize=0x04
