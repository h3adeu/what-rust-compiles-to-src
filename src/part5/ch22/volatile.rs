// volatile の有無で、最適化が何をするかを見る。
#![no_std]

use core::ptr::{read_volatile, write_volatile};

const REG: *mut u32 = 0x4000_0000 as *mut u32;

// 普通の書き込み。同じ場所へ3回書く。
#[unsafe(no_mangle)]
pub unsafe fn write_plain() {
    unsafe {
        *REG = 1;
        *REG = 2;
        *REG = 3;
    }
}

// volatile な書き込み。3回とも残るはず。
#[unsafe(no_mangle)]
pub unsafe fn write_vol() {
    unsafe {
        write_volatile(REG, 1);
        write_volatile(REG, 2);
        write_volatile(REG, 3);
    }
}

// 普通の読み出し。2回読んで足す。
#[unsafe(no_mangle)]
pub unsafe fn read_plain() -> u32 {
    unsafe { (*REG).wrapping_add(*REG) }
}

// volatile な読み出し。2回とも残るはず。
#[unsafe(no_mangle)]
pub unsafe fn read_vol() -> u32 {
    unsafe { read_volatile(REG).wrapping_add(read_volatile(REG)) }
}

// 状態ビットが立つまで待つ。普通の読み出しだと無限ループになる。
#[unsafe(no_mangle)]
pub unsafe fn wait_ready_plain() {
    unsafe {
        while *REG & 1 == 0 {}
    }
}

#[unsafe(no_mangle)]
pub unsafe fn wait_ready_vol() {
    unsafe {
        while read_volatile(REG) & 1 == 0 {
            core::hint::spin_loop();
        }
    }
}
