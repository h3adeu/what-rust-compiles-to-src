// x86-64 と Cortex-M で生成コードがどう変わるかを比べる題材。
#![no_std]

#[unsafe(no_mangle)]
pub fn add3(a: u32, b: u32, c: u32) -> u32 {
    a.wrapping_add(b).wrapping_add(c)
}

#[unsafe(no_mangle)]
pub fn times5(x: u32) -> u32 {
    x.wrapping_mul(5)
}

#[unsafe(no_mangle)]
pub fn select(flag: bool, a: u32, b: u32) -> u32 {
    if flag { a } else { b }
}

#[unsafe(no_mangle)]
pub fn sum_slice(v: &[u32]) -> u32 {
    v.iter().copied().fold(0u32, u32::wrapping_add)
}

#[unsafe(no_mangle)]
pub fn set_field(reg: u32, value: u32) -> u32 {
    (reg & !0x0f00) | ((value & 0xf) << 8)
}

#[unsafe(no_mangle)]
pub fn divide(a: u32, b: u32) -> u32 {
    a / b
}

#[unsafe(no_mangle)]
pub fn float_mix(a: f32, b: f32) -> f32 {
    a * b + 1.0
}
