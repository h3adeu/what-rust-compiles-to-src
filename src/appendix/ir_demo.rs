// LLVM IR の読み方を示すための題材。
#![no_std]

#[repr(C)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[unsafe(no_mangle)]
pub fn field_access(p: &Point) -> i32 {
    p.x.wrapping_add(p.y)
}

#[unsafe(no_mangle)]
pub fn branch(a: i32, b: i32) -> i32 {
    if a > b { a.wrapping_mul(2) } else { b.wrapping_add(1) }
}

#[unsafe(no_mangle)]
pub fn loop_sum(v: &[u32]) -> u32 {
    let mut s = 0u32;
    for &x in v {
        s = s.wrapping_add(x);
    }
    s
}

#[unsafe(no_mangle)]
pub fn maybe(v: &[u32], i: usize) -> Option<u32> {
    v.get(i).copied()
}
