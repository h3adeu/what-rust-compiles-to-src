// サイズ削減の効果を測るための題材。
// sizedemo.rs から書式化を外し、添字アクセスを get に変えた版。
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
    let _ = uart.write_str("checksum computed\n"); // 書式化を使わない
    // get に変えた版。元の版でも、最適化でパニックの経路は消えていた
    let n = data.get((c as usize) % data.len()).copied().unwrap_or(0); // パニックしない
    unsafe { write_volatile(0x4000_0004 as *mut u8, n) };
    loop {}
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
