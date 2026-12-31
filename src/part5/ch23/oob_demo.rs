fn main() {
    let mut a = [1u32, 2, 3];
    let p = a.as_mut_ptr();
    unsafe {
        // 配列は 12 バイト。add(3) は末尾のすぐ先（オフセット 0xc）を指す
        // 範囲外への書き込み。通常の実行では何も起きないことが多い
        *p.add(3) = 99;
    }
    println!("{a:?}");
}

// 23.5 の Miri による範囲外アクセスの出力の再現用。Miri の報告の行番号（src/main.rs:7:9）が変わらないよう、説明は末尾に置く。
// cargo new で作ったプロジェクトの src/main.rs にこのファイルを写し、次を実行する。
//   cargo +nightly-2026-09-20 miri run
// alloc の番号は Miri の版で変わる（リストは nightly-2026-04-01 で採取）。
