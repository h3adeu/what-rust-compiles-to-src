// Intel 記法と AT&T 記法の対訳を得るための題材。
#![no_std]

#[unsafe(no_mangle)]
pub fn demo(p: *mut u32, i: usize, v: u32) -> u32 {
    unsafe {
        // メモリへの書き込みと読み出し、スケール付きアドレッシング、lea による乗算と加算
        *p.add(i) = v;
        let a = *p.add(1);
        let b = a.wrapping_mul(8).wrapping_add(3);
        core::ptr::write_volatile(p, b);
        b
    }
}

#[unsafe(no_mangle)]
pub fn small(a: u8, b: u8) -> u8 {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub fn wide(a: u64, b: u64) -> u64 {
    a.wrapping_sub(b)
}

#[unsafe(no_mangle)]
pub fn branchy(a: i32) -> i32 {
    if a < 0 { -a } else { a }
}
