// オーバーフローの扱いを5通り並べて、生成コードの差を見る。
#[unsafe(no_mangle)]
pub fn plain_add(a: i32, b: i32) -> i32 {
    a + b
}

#[unsafe(no_mangle)]
pub fn wrapping(a: i32, b: i32) -> i32 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub fn checked(a: i32, b: i32) -> Option<i32> {
    a.checked_add(b)
}

#[unsafe(no_mangle)]
pub fn saturating(a: i32, b: i32) -> i32 {
    a.saturating_add(b)
}

#[unsafe(no_mangle)]
pub fn overflowing(a: i32, b: i32) -> (i32, bool) {
    a.overflowing_add(b)
}
