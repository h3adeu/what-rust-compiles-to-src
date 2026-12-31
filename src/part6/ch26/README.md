# 第26章のサンプル

`interop.rs` は x86-64 の生成コードを見るための版（`no_std`）。
`main.c` と組み合わせて実際に動かす場合は、`interop.rs` の1〜37行から
`#![no_std]` の行を除いて `lib.rs` に保存し、`std` を使う静的ライブラリとして
ビルドする（`no_std` の静的ライブラリにはパニックハンドラが要る）。

```sh
sed -n '1,37p' interop.rs | grep -v '^#!\[no_std\]' > lib.rs
rustc --edition 2024 --crate-type=staticlib -C opt-level=3 -o librustside.a lib.rs
cc -O2 main.c librustside.a -o demo
./demo
```
