// 序章で使う最小例。引数を 2 倍して返すだけの関数。
#[unsafe(no_mangle)]
pub fn twice(x: i64) -> i64 {
    x * 2
}
