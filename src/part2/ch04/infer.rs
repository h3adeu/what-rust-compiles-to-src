// 型推論の結果が命令幅に出ることを見る。
// どちらも「3 で割る」だけだが、決まる型が違う（div_i64 の d は注釈なしでも i64 になる）。
#[unsafe(no_mangle)]
pub fn div_default(a: i32) -> i32 {
    let d = 3; // 注釈はないが、a / d で a と組になるので i32 に決まる
    a / d
}

#[unsafe(no_mangle)]
pub fn div_i64(a: i64) -> i64 {
    let d: i64 = 3;
    a / d
}
