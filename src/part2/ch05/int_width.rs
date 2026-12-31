// 整数の幅と命令の幅が一致するとは限らないことを見る。
// C と違い、小さい整数どうしの演算が int へ昇格することはない。
#[unsafe(no_mangle)]
pub fn add_u8(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub fn add_u16(a: u16, b: u16) -> u16 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub fn add_u32(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub fn add_u64(a: u64, b: u64) -> u64 {
    a.wrapping_add(b)
}

// u8 どうしの掛け算。C なら int に昇格してから掛けて切り詰める。
#[unsafe(no_mangle)]
pub fn mul_u8(a: u8, b: u8) -> u8 {
    a.wrapping_mul(b)
}
