// レジスタの読み書き権限を型で表す。実行時のコストがないことを確かめる。
#![no_std]

use core::cell::UnsafeCell;
use core::marker::PhantomData;
use core::ptr::{read_volatile, write_volatile};

// 権限を表す印。フィールドを持たないので大きさは 0。
pub struct ReadOnly;
pub struct WriteOnly;
pub struct ReadWrite;

// UnsafeCell で包むのは、共有参照ごしに書き換えるため。
// 包まずに &T を *mut T へキャストして書くと未定義動作になる（単純な形ならコンパイラも拒否する）。
#[repr(transparent)]
pub struct Reg<T, ACCESS> {
    value: UnsafeCell<T>,
    _access: PhantomData<ACCESS>,
}

impl<T: Copy> Reg<T, ReadOnly> {
    #[inline(always)]
    pub fn read(&self) -> T {
        unsafe { read_volatile(self.value.get()) }
    }
}

impl<T: Copy> Reg<T, ReadWrite> {
    #[inline(always)]
    pub fn read(&self) -> T {
        unsafe { read_volatile(self.value.get()) }
    }

    #[inline(always)]
    pub fn write(&self, v: T) {
        unsafe { write_volatile(self.value.get(), v) };
    }
}

impl<T: Copy> Reg<T, WriteOnly> {
    #[inline(always)]
    pub fn write(&self, v: T) {
        unsafe { write_volatile(self.value.get(), v) };
    }
}

// ペリフェラルのレジスタマップ。オフセットは宣言順で決まる。
#[repr(C)]
pub struct Uart {
    pub data: Reg<u32, ReadWrite>,   // +0x00
    pub status: Reg<u32, ReadOnly>,  // +0x04
    pub control: Reg<u32, WriteOnly>, // +0x08
    pub baud: Reg<u32, ReadWrite>,   // +0x0c
}

impl Uart {
    /// 指定したアドレスのペリフェラルを指す参照を作る。
    ///
    /// # Safety
    /// base が実在する UART を指しており、他に参照が存在しないこと。
    pub const unsafe fn at(base: usize) -> &'static Uart {
        unsafe { &*(base as *const Uart) }
    }
}

const UART0: usize = 0x4000_1000;

// 型を使った版。
#[unsafe(no_mangle)]
pub fn send_typed(byte: u8) {
    let uart = unsafe { Uart::at(UART0) };
    while uart.status.read() & 0x20 == 0 {
        core::hint::spin_loop();
    }
    uart.data.write(byte as u32);
}

// 生ポインタで直接書いた版。比較対象。
#[unsafe(no_mangle)]
pub unsafe fn send_raw(byte: u8) {
    unsafe {
        while read_volatile((UART0 + 4) as *const u32) & 0x20 == 0 {
            core::hint::spin_loop();
        }
        write_volatile(UART0 as *mut u32, byte as u32);
    }
}

// 大きさが増えていないことを確かめる。
#[unsafe(no_mangle)]
pub fn size_uart() -> usize {
    core::mem::size_of::<Uart>()
}
