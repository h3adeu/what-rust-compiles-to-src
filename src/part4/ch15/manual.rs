// Drop を抑止したり、値を差し替えたりする道具を見る。
use core::mem::{self, ManuallyDrop};

unsafe extern "C" {
    fn notify(id: u32);
}

pub struct Guard(pub u32);

impl Drop for Guard {
    fn drop(&mut self) {
        unsafe { notify(self.0) };
    }
}

// 普通に解放される。
#[unsafe(no_mangle)]
pub fn normal() {
    let _g = Guard(1);
}

// forget で解放を抑止する。
#[unsafe(no_mangle)]
pub fn forgotten() {
    let g = Guard(1);
    mem::forget(g);
}

// ManuallyDrop で包む。
#[unsafe(no_mangle)]
pub fn wrapped() {
    let _g = ManuallyDrop::new(Guard(1));
}

// replace で中身を入れ替える。古い値は返され、この関数の終わりで解放される。
#[unsafe(no_mangle)]
pub fn replaced(slot: &mut Guard) -> u32 {
    let old = mem::replace(slot, Guard(2));
    old.0
}

// Option::take は中身を取り出して None を残す（mem::take は Default の値と入れ替える）。
#[unsafe(no_mangle)]
pub fn taken(slot: &mut Option<Guard>) -> u32 {
    match slot.take() {
        Some(g) => g.0,
        None => 0,
    }
}
