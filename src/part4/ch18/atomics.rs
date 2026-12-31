// アトミック操作とメモリ順序が、どの命令になるかを見る。
use core::sync::atomic::{fence, AtomicU32, AtomicUsize, Ordering};

// 比較のための非アトミックな読み書き。
#[unsafe(no_mangle)]
pub fn plain_load(p: &u32) -> u32 {
    *p
}

#[unsafe(no_mangle)]
pub fn plain_store(p: &mut u32, v: u32) {
    *p = v;
}

// 読み出しの順序別。
#[unsafe(no_mangle)]
pub fn load_relaxed(a: &AtomicU32) -> u32 {
    a.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub fn load_acquire(a: &AtomicU32) -> u32 {
    a.load(Ordering::Acquire)
}

#[unsafe(no_mangle)]
pub fn load_seqcst(a: &AtomicU32) -> u32 {
    a.load(Ordering::SeqCst)
}

// 書き込みの順序別。
#[unsafe(no_mangle)]
pub fn store_relaxed(a: &AtomicU32, v: u32) {
    a.store(v, Ordering::Relaxed);
}

#[unsafe(no_mangle)]
pub fn store_release(a: &AtomicU32, v: u32) {
    a.store(v, Ordering::Release);
}

#[unsafe(no_mangle)]
pub fn store_seqcst(a: &AtomicU32, v: u32) {
    a.store(v, Ordering::SeqCst);
}

// 読み出しと書き込みを伴う操作。
#[unsafe(no_mangle)]
pub fn fetch_add(a: &AtomicUsize) -> usize {
    a.fetch_add(1, Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub fn compare_exchange(a: &AtomicU32, old: u32, new: u32) -> bool {
    a.compare_exchange(old, new, Ordering::AcqRel, Ordering::Relaxed)
        .is_ok()
}

// フェンス。
#[unsafe(no_mangle)]
pub fn fence_acquire() {
    fence(Ordering::Acquire);
}

#[unsafe(no_mangle)]
pub fn fence_seqcst() {
    fence(Ordering::SeqCst);
}

// 典型的な受け渡し。データを書いてからフラグを立てる。
#[unsafe(no_mangle)]
pub fn publish(data: &mut u32, flag: &AtomicU32, v: u32) {
    *data = v;
    flag.store(1, Ordering::Release);
}

#[unsafe(no_mangle)]
pub fn consume(data: &u32, flag: &AtomicU32) -> Option<u32> {
    if flag.load(Ordering::Acquire) == 1 {
        Some(*data)
    } else {
        None
    }
}
