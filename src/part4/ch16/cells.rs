// Cell / RefCell / Mutex の実行時コストを見る。
use core::cell::{Cell, RefCell};
use core::mem::size_of;
use std::sync::Mutex;

// 素の書き換え。比較対象。
#[unsafe(no_mangle)]
pub fn plain_add(v: &mut u32, n: u32) {
    *v = v.wrapping_add(n);
}

// Cell。取り出して書き戻すだけ。検査なし。
#[unsafe(no_mangle)]
pub fn cell_add(c: &Cell<u32>, n: u32) {
    c.set(c.get().wrapping_add(n));
}

// RefCell。実行時に借用状態を検査する。
#[unsafe(no_mangle)]
pub fn refcell_add(c: &RefCell<u32>, n: u32) {
    let mut r = c.borrow_mut();
    *r = r.wrapping_add(n);
}

// try 版。パニックの代わりに Result を返す。
#[unsafe(no_mangle)]
pub fn refcell_try_add(c: &RefCell<u32>, n: u32) -> bool {
    match c.try_borrow_mut() {
        Ok(mut r) => {
            *r = r.wrapping_add(n);
            true
        }
        Err(_) => false,
    }
}

// Mutex。ロックを取る。
#[unsafe(no_mangle)]
pub fn mutex_add(m: &Mutex<u32>, n: u32) {
    let mut g = m.lock().unwrap();
    *g = g.wrapping_add(n);
}

#[unsafe(no_mangle)]
pub fn size_cell() -> usize {
    size_of::<Cell<u32>>()
}

#[unsafe(no_mangle)]
pub fn size_refcell() -> usize {
    size_of::<RefCell<u32>>()
}

#[unsafe(no_mangle)]
pub fn size_mutex() -> usize {
    size_of::<Mutex<u32>>()
}
