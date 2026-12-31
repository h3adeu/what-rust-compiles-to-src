// 第21章のカーネルを bootloader 0.11 で起動するための版。
// シリアルポートの扱いは ../../kernel.rs と同じ。入口だけをブートローダの約束（entry_point!）に合わせる。
// VGA のテキスト画面（0xb8000）は使わない。このブートローダは画面をフレームバッファで渡すため。
#![no_std]
#![no_main]

use bootloader_api::{entry_point, BootInfo};
use core::fmt::Write;
use core::panic::PanicInfo;

const COM1: u16 = 0x3f8;

unsafe fn outb(port: u16, value: u8) {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") port, in("al") value,
                         options(nomem, nostack, preserves_flags));
    }
}

unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    unsafe {
        core::arch::asm!("in al, dx", out("al") value, in("dx") port,
                         options(nomem, nostack, preserves_flags));
    }
    value
}

pub struct Serial;

impl Serial {
    pub fn init() -> Self {
        unsafe {
            outb(COM1 + 1, 0x00);
            outb(COM1 + 3, 0x80);
            outb(COM1 + 0, 0x01);
            outb(COM1 + 1, 0x00);
            outb(COM1 + 3, 0x03);
            outb(COM1 + 2, 0xc7);
        }
        Serial
    }

    fn write_byte(&mut self, b: u8) {
        while unsafe { inb(COM1 + 5) } & 0x20 == 0 {
            core::hint::spin_loop();
        }
        unsafe { outb(COM1, b) };
    }
}

impl Write for Serial {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for b in s.as_bytes() {
            self.write_byte(*b);
        }
        Ok(())
    }
}

entry_point!(kernel_main);

fn kernel_main(_boot_info: &'static mut BootInfo) -> ! {
    let mut serial = Serial::init();
    let _ = writeln!(serial, "booted: rustc 1.98.1, opt-level=3");
    // isa-debug-exit を付けて起動したときは、ここで QEMU が終わる（終了コードは (0x10<<1)|1 = 33）
    unsafe { outb(0xf4, 0x10) };
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
