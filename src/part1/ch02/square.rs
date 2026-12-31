// 工程ごとの中間表現を見比べるための最小関数。
#[unsafe(no_mangle)]
pub fn square(x: i32) -> i32 {
    x * x
}
