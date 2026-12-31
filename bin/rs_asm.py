#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""rs_asm.py — Rust ソースから x86-64 アセンブラ（Intel 記法）を採取する。

本書の x86-64 の関数単位のリストは、このスクリプトの出力そのものを使う。手で書き写さない（objdump・Cortex-M・AArch64 のリストは各節に採り方を書く）。

    bin/rs_asm.py src/part2/ch05/add.rs -O 0
    bin/rs_asm.py src/part2/ch05/add.rs -O 3 --symbol add_i32

既定では、アセンブラ指示（.cfi_* や .section など）を落として命令とラベルだけを
残す。指示も含めた素の出力が要るときは --raw を付ける。
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

TOOLCHAIN = "1.98.1"
TARGET = "x86_64-unknown-linux-gnu"
EDITION = "2024"

# 読むうえで意味のない指示。行頭タブの後にこれらが来る行は落とす。
_DROP_DIRECTIVES = (
    ".cfi_", ".file", ".section", ".type", ".size", ".p2align", ".ident",
    ".addrsig", ".globl", ".hidden", ".weak", ".protected", ".intel_syntax",
    ".text", ".bss", ".local", ".comm", ".no_dead_strip", ".subsections",
)


def compile_asm(src: Path, opt: str, extra: list[str]) -> str:
    """rustc を呼んでアセンブラ出力（素）を文字列で返す。"""
    body = src.read_text(encoding="utf-8")
    crate_type = "bin" if re.search(r"^\s*fn\s+main\s*\(", body, re.M) else "lib"
    with tempfile.TemporaryDirectory() as td:
        out = Path(td) / "out.s"
        cmd = [
            "rustc", f"+{TOOLCHAIN}", "--edition", EDITION, "--target", TARGET,
            f"--crate-type={crate_type}",
            "-C", f"opt-level={opt}",
            "-C", "debuginfo=0",
            "-C", "llvm-args=--x86-asm-syntax=intel",
            "--emit=asm", "-o", str(out), str(src),
        ] + extra
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            sys.stderr.write(proc.stderr)
            sys.exit(proc.returncode)
        if proc.stderr.strip():          # 警告は残す（握りつぶさない）
            sys.stderr.write(proc.stderr)
        return out.read_text(encoding="utf-8")


def extract_symbol(asm: str, symbol: str) -> str:
    """`symbol:` から対応する .Lfunc_endN までを切り出す。"""
    lines = asm.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line.rstrip().rstrip(":") == symbol and line.rstrip().endswith(":"):
            start = i
            break
    if start is None:
        sys.exit(f"シンボル {symbol!r} が見つかりません")
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^\.Lfunc_end\d+:", lines[j]):
            end = j
            break
    return "\n".join(lines[start:end])


def strip_directives(asm: str) -> str:
    """命令とラベルだけを残す。"""
    kept: list[str] = []
    for line in asm.splitlines():
        stripped = line.strip()
        if not stripped:
            continue
        if stripped.startswith(_DROP_DIRECTIVES):
            continue
        kept.append(line.rstrip())
    # 連続する空行は作らないので、そのまま返す
    return "\n".join(kept)


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("source", type=Path)
    ap.add_argument("-O", "--opt-level", default="0",
                    help="rustc の opt-level（0/1/2/3/s/z）")
    ap.add_argument("-o", "--output", type=Path, help="書き出し先（既定は標準出力）")
    ap.add_argument("--symbol", help="この関数ラベルの本体だけを切り出す")
    ap.add_argument("--raw", action="store_true", help="アセンブラ指示を落とさない")
    ap.add_argument("--rustc-arg", action="append", default=[],
                    help="rustc へそのまま渡す追加引数（複数可）")
    args = ap.parse_args()

    if shutil.which("rustc") is None:
        sys.exit("rustc が見つかりません。rustup でツールチェインを入れてください。")

    asm = compile_asm(args.source, args.opt_level, args.rustc_arg)
    if args.symbol:
        asm = extract_symbol(asm, args.symbol)
    if not args.raw:
        asm = strip_directives(asm)
    asm = asm.rstrip() + "\n"

    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(asm, encoding="utf-8")
        print(f"{args.output}  ({len(asm.splitlines())} 行)", file=sys.stderr)
    else:
        sys.stdout.write(asm)


if __name__ == "__main__":
    main()
