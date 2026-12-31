#!/usr/bin/env sh
#
# rs_build.sh — macOS でも Linux でも、x86-64 Linux の実行ファイル（ELF）を作る。
#
#   bin/rs_build.sh src/part1/ch02/hello.rs [出力名] [opt-level]
#
# rustup に同梱の rust-lld をリンカに使う。ld.lld という名前で呼ぶと GNU 互換
# モードで動くため、シンボリックリンクを一度だけ作ってそれを渡す。
# ターゲットに musl を選ぶのは、libc と起動用オブジェクトまで rustup が配るため、
# 外部のクロスツールチェインなしでリンクが完結するからである。

set -e

SRC="$1"
OUT="${2:-$(basename "$SRC" .rs)}"
OPT="${3:-0}"
TARGET=x86_64-unknown-linux-musl

SYSROOT=$(rustc --print sysroot)
HOST=$(rustc -vV | sed -n 's/^host: //p')
LLD_DIR="${TMPDIR:-/tmp}/rs-lld"
mkdir -p "$LLD_DIR"
ln -sf "$SYSROOT/lib/rustlib/$HOST/bin/rust-lld" "$LLD_DIR/ld.lld"

rustc --edition 2024 --target "$TARGET" \
  -C "opt-level=$OPT" \
  -C linker="$LLD_DIR/ld.lld" \
  -C linker-flavor=ld \
  -o "$OUT" "$SRC"

echo "$OUT を生成しました（$TARGET, opt-level=${OPT}）" >&2

# EOF
