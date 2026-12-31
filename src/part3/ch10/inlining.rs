// インライン化の指示が生成コードに与える影響を見る。

fn helper_default(x: u64) -> u64 {
    x.wrapping_mul(3).wrapping_add(7)
}

#[inline(never)]
fn helper_never(x: u64) -> u64 {
    x.wrapping_mul(3).wrapping_add(7)
}

#[unsafe(no_mangle)]
pub fn call_default(a: u64) -> u64 {
    helper_default(a).wrapping_add(helper_default(a.wrapping_add(1)))
}

#[unsafe(no_mangle)]
pub fn call_never(a: u64) -> u64 {
    helper_never(a).wrapping_add(helper_never(a.wrapping_add(1)))
}
