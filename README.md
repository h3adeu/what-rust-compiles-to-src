# 『Rust は何にコンパイルされるのか』サンプルコード

書籍『Rust は何にコンパイルされるのか ― x86-64 アセンブラで追う言語機能』（艶雨）のサンプルコードです。
本文にファイル名付きで載せたソースと、生成コードの採取に使ったスクリプトを収めています。

## 準備

[rustup](https://rustup.rs/) を入れてください。
版は `rust-toolchain.toml` で 1.98.1 に固定してあります。ほかのターゲットや道具の入れ方は、本書の序章と付録Cで説明しています。

## 使い方

コマンドは、このフォルダの直下で実行します。

```sh
# x86-64 のアセンブラ（Intel 記法）を採る。-O は最適化レベル
python3 bin/rs_asm.py src/part1/ch02/square.rs -O 3

# x86-64 Linux の実行ファイルを作る（macOS でも可）
rustup target add x86_64-unknown-linux-musl
sh bin/rs_build.sh src/part1/ch02/hello.rs hello
```

## 構成

| パス | 内容 |
|---|---|
| `src/ch00/` | 序章 |
| `src/part1/`〜`src/part6/` | 第1部〜第6部。その下は章ごと（第28章はソースなし） |
| `src/appendix/` | 付録 |
| `bin/rs_asm.py` | アセンブラの採取 |
| `bin/rs_build.sh` | x86-64 Linux の実行ファイルの作成 |

コンパイルエラーや未定義動作を示すためのサンプルもあります（`src/part1/ch01/move_error.rs`、`src/part5/ch23/ub_demo.rs` など）。該当する節の説明と合わせて読んでください。

## ライセンス

このリポジトリのコードは MIT License です。書籍の本文と図は対象に含みません。
