// サイズ削減の効果を測るための題材。
// 書式化と添字アクセスを含む、ありがちな no_std のコード。
#![no_std]
#![no_main]

use core::fmt::Write;
use core::panic::PanicInfo;
use core::ptr::write_volatile;

struct Uart;

impl Write for Uart {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for &b in s.as_bytes() {
            unsafe { write_volatile(0x4000_0000 as *mut u8, b) };
        }
        Ok(())
    }
}

fn checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    for (i, &b) in data.iter().enumerate() {
        sum = sum.wrapping_add((b as u32).wrapping_mul(i as u32 + 1));
    }
    sum
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let data = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let c = checksum(&data);
    let mut uart = Uart;
    let _ = writeln!(uart, "checksum = {c:#010x}");
    // 添字は % data.len() で範囲内と分かるので、最適化するとパニック経路は消える
    let n = data[(c as usize) % data.len()];
    unsafe { write_volatile(0x4000_0004 as *mut u8, n) };
    loop {}
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
