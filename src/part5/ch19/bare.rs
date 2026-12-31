// 標準ライブラリもエントリポイントも自前で用意する最小の実行可能クレート。
// ターゲットは x86_64-unknown-none（OS を前提としない）。
#![no_std]
#![no_main]

use core::panic::PanicInfo;

// パニック時の処理。戻らない関数である必要がある。
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// リンカが探すエントリポイント。名前を固定する。
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut acc = 0u32;
    for i in 0..10u32 {
        acc = acc.wrapping_add(i);
    }
    // 結果を使わないと最適化で消えるので、書き込み先を volatile にする
    unsafe { core::ptr::write_volatile(0x8000_0000 as *mut u32, acc) };
    loop {}
}
