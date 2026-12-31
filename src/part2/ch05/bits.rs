// ビット演算と、組込みで誤解されやすい点を見る。
#[unsafe(no_mangle)]
pub fn shift_left(a: u32, n: u32) -> u32 {
    a << n
}

#[unsafe(no_mangle)]
pub fn shift_left_wrapping(a: u32, n: u32) -> u32 {
    a.wrapping_shl(n)
}

#[unsafe(no_mangle)]
pub fn rotate(a: u32) -> u32 {
    a.rotate_left(8)
}

#[unsafe(no_mangle)]
pub fn popcount(a: u32) -> u32 {
    a.count_ones()
}

#[unsafe(no_mangle)]
pub fn leading(a: u32) -> u32 {
    a.leading_zeros()
}

// レジスタのビットフィールドを書き換える典型的な形。
#[unsafe(no_mangle)]
pub fn set_field(reg: u32, value: u32) -> u32 {
    (reg & !0x0f00) | ((value & 0xf) << 8)
}
