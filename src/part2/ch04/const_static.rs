// const と static で、値の置かれ方がどう変わるかを見る。
pub const LIMIT: u32 = 1000;
pub static THRESHOLD: u32 = 1000;

#[unsafe(no_mangle)]
pub fn use_const(x: u32) -> u32 {
    x.wrapping_add(LIMIT)
}

#[unsafe(no_mangle)]
pub fn use_static(x: u32) -> u32 {
    x.wrapping_add(THRESHOLD)
}
