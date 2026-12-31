// `as` による変換が、どの命令になるかを見る。
#[unsafe(no_mangle)]
pub fn truncate(a: u32) -> u8 {
    a as u8
}

#[unsafe(no_mangle)]
pub fn sign_extend(a: i8) -> i32 {
    a as i32
}

#[unsafe(no_mangle)]
pub fn zero_extend(a: u8) -> u32 {
    a as u32
}

#[unsafe(no_mangle)]
pub fn float_to_int(a: f64) -> i32 {
    a as i32
}

#[unsafe(no_mangle)]
pub fn int_to_float(a: i32) -> f64 {
    a as f64
}

#[unsafe(no_mangle)]
pub fn try_narrow(a: u32) -> Option<u8> {
    u8::try_from(a).ok()
}
