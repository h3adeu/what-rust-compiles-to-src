// 浮動小数点が SSE の命令になることを見る。
#[unsafe(no_mangle)]
pub fn add_f32(a: f32, b: f32) -> f32 {
    a + b
}

#[unsafe(no_mangle)]
pub fn add_f64(a: f64, b: f64) -> f64 {
    a + b
}

#[unsafe(no_mangle)]
pub fn mul_add(a: f64, b: f64, c: f64) -> f64 {
    a * b + c
}

// 加算の順序を入れ替えてよいか。結合則が成り立たないので、
// 最適化は勝手に並べ替えられない。
#[unsafe(no_mangle)]
pub fn sum4(v: &[f64; 4]) -> f64 {
    v[0] + v[1] + v[2] + v[3]
}
