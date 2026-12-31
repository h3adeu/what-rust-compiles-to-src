// 画面とシリアルポートに文字を出すだけの最小カーネル。
// ターゲットは x86_64-unknown-none。64 ビットモードで開始する前提で書く
// （ブートローダがモード切り替えとページテーブルの用意を済ませている）。
#![no_std]
#![no_main]

use core::fmt::Write;
use core::panic::PanicInfo;
use core::ptr::write_volatile;

// ---- VGA テキストバッファ ------------------------------------------------
// 0xb8000 から 80x25 の画面。1 文字あたり 2 バイト（文字コードと属性）。
const VGA_BUFFER: *mut u16 = 0xb8000 as *mut u16;
const VGA_WIDTH: usize = 80;

fn print_at(row: usize, s: &[u8]) {
    for (i, &b) in s.iter().enumerate() {
        if i >= VGA_WIDTH {
            break;
        }
        // 上位 8 ビットが属性（0x07 は黒地に明るい灰色）、下位が文字コード
        let cell = 0x0700u16 | b as u16;
        // 整数から作ったポインタには「割り当て」がなく add の安全性要件を満たせないので wrapping_add にする
        unsafe { write_volatile(VGA_BUFFER.wrapping_add(row * VGA_WIDTH + i), cell) };
    }
}

// ---- シリアルポート（16550 互換の UART）-------------------------------------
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
    /// 115200 bps、8N1 に設定する。
    pub fn init() -> Self {
        unsafe {
            outb(COM1 + 1, 0x00); // 割り込みを止める
            outb(COM1 + 3, 0x80); // 分周比レジスタを見えるようにする
            outb(COM1 + 0, 0x01); // 分周比 1（115200 bps）
            outb(COM1 + 1, 0x00);
            outb(COM1 + 3, 0x03); // 8 ビット、パリティなし、ストップ 1
            outb(COM1 + 2, 0xc7); // FIFO を有効にして閾値を 14 に
        }
        Serial
    }

    fn write_byte(&mut self, b: u8) {
        // 送信バッファが空くまで待つ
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

// ---- エントリポイント ----------------------------------------------------
#[unsafe(no_mangle)]
#[unsafe(link_section = ".text._start")]
pub extern "C" fn _start() -> ! {
    print_at(0, b"Hello from a Rust kernel");

    let mut serial = Serial::init();
    let _ = writeln!(serial, "booted: rustc 1.98.1, opt-level=3");

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    print_at(24, b"PANIC");
    loop {}
}
