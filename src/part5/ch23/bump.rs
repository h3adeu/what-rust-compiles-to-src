// いちばん単純なアロケータ。確保するだけで、個別の解放をしない。
// 起動時に確保したものを以後は解放しない用途なら、これで足りる場面がある。
#![no_std]
#![no_main]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::alloc::{GlobalAlloc, Layout};
use core::cell::UnsafeCell;
use core::panic::PanicInfo;
use core::ptr::{null_mut, write_volatile};
use core::sync::atomic::{AtomicUsize, Ordering};

const HEAP_SIZE: usize = 16 * 1024;

#[repr(C, align(16))]
struct Heap(UnsafeCell<[u8; HEAP_SIZE]>);

// 中身に触れるのは BumpAlloc だけで、同じ領域を二度渡さないので共有してよい。
unsafe impl Sync for Heap {}

static HEAP: Heap = Heap(UnsafeCell::new([0; HEAP_SIZE]));

pub struct BumpAlloc {
    next: AtomicUsize,
}

unsafe impl GlobalAlloc for BumpAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let base = HEAP.0.get() as usize;
        let mut cur = self.next.load(Ordering::Relaxed);
        loop {
            // アラインメントに合わせて切り上げる
            let start = (base + cur + layout.align() - 1) & !(layout.align() - 1);
            let end = match start.checked_add(layout.size()) {
                Some(e) => e,
                None => return null_mut(),
            };
            if end > base + HEAP_SIZE {
                return null_mut(); // 足りない
            }
            let new_next = end - base;
            match self.next.compare_exchange_weak(
                cur,
                new_next,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return start as *mut u8,
                Err(actual) => cur = actual,
            }
        }
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // 何もしない。個別の解放は行わない。
    }
}

#[global_allocator]
static ALLOC: BumpAlloc = BumpAlloc {
    next: AtomicUsize::new(0),
};

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let b = Box::new(0x1234_5678u32);
    let mut v: Vec<u32> = Vec::with_capacity(8);
    for i in 0..8 {
        v.push(i);
    }
    let sum = v.iter().copied().fold(0u32, u32::wrapping_add);

    unsafe {
        write_volatile(0xb8000 as *mut u32, *b);
        write_volatile(0xb8004 as *mut u32, sum);
    }
    loop {}
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    loop {}
}
