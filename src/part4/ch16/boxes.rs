// Box のヒープ確保と解放を見る。
use core::mem::size_of;

#[unsafe(no_mangle)]
pub fn make_box(v: u64) -> Box<u64> {
    Box::new(v)
}

#[unsafe(no_mangle)]
pub fn read_box(b: &Box<u64>) -> u64 {
    **b
}

#[unsafe(no_mangle)]
pub fn drop_box(b: Box<u64>) {
    drop(b);
}

#[unsafe(no_mangle)]
pub fn size_box() -> usize {
    size_of::<Box<u64>>()
}

#[unsafe(no_mangle)]
pub fn size_opt_box() -> usize {
    size_of::<Option<Box<u64>>>()
}

// 大きな値を Box に入れる。スタックを経由するか。
pub struct Big(pub [u64; 128]);

#[unsafe(no_mangle)]
pub fn make_big_box() -> Box<Big> {
    Box::new(Big([0; 128]))
}
