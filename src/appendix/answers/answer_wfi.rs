// 付録F 課題1 の解答: ビジーループを割り込み待ちに置き換える。
#![no_std]

/// 割り込みが来るまで CPU を止める。
/// x86-64 では hlt、Cortex-M では wfi。
#[inline(always)]
pub fn wait_for_interrupt() {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
    }
    #[cfg(target_arch = "arm")]
    unsafe {
        core::arch::asm!("wfi", options(nomem, nostack, preserves_flags));
    }
}

/// 比較対象。ビジーループ版。
#[inline(always)]
pub fn spin() {
    core::hint::spin_loop();
}

#[unsafe(no_mangle)]
pub fn idle_wfi() {
    wait_for_interrupt();
}

#[unsafe(no_mangle)]
pub fn idle_spin() {
    spin();
}
