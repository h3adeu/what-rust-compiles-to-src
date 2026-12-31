#[inline(never)]
fn two_muts(a: &mut u32, b: &mut u32) -> u32 {
    *a = 1;
    *b = 2;
    *a + 10
}

fn main() {
    let mut x = 0u32;
    let p: *mut u32 = &mut x;
    // ここが違反。&mut は同時にひとつしか存在できない
    let r = unsafe { two_muts(&mut *p, &mut *p) };
    println!("{r}");
}

// リスト23-15 の本体。Miri の報告の行番号（src/main.rs:2:13 と 12:31）が変わらないよう、説明は末尾に置く。
// 未定義動作が、最適化レベルで答えを変える例。
// 同じ場所を指す &mut を2つ作っているのが違反。
// cargo run では 12、cargo run --release では 11 になる。
// タグ（<553>）と alloc の番号は Miri の版で変わる。
