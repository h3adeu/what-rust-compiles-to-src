// C から呼べる関数と、C を呼ぶ関数。
#![no_std]

use core::ffi::{c_char, c_int};

// --- C から呼ばれる側 ---

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

// C の ABI で公開する。名前も修飾しない。
#[unsafe(no_mangle)]
pub extern "C" fn rust_add(a: c_int, b: c_int) -> c_int {
    a.wrapping_add(b)
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_move_point(p: Point, dx: i32, dy: i32) -> Point {
    Point {
        x: p.x.wrapping_add(dx),
        y: p.y.wrapping_add(dy),
    }
}

// ポインタと長さで受け取る。C の配列に対応する。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_sum(data: *const i32, len: usize) -> i32 {
    if data.is_null() {
        return 0;
    }
    let s = unsafe { core::slice::from_raw_parts(data, len) };
    s.iter().copied().fold(0i32, i32::wrapping_add)
}

// --- C を呼ぶ側 ---

unsafe extern "C" {
    fn c_strlen(s: *const c_char) -> usize;
    fn c_multiply(a: c_int, b: c_int) -> c_int;
}

#[unsafe(no_mangle)]
pub unsafe fn call_c(a: c_int, b: c_int) -> c_int {
    unsafe { c_multiply(a, b) }
}

#[unsafe(no_mangle)]
pub unsafe fn measure(s: *const c_char) -> usize {
    unsafe { c_strlen(s) }
}
