// alloc を有効にすると Vec と String が使える。
// ただしグローバルアロケータを用意しないとリンクできない。
#![no_std]

extern crate alloc;

use alloc::vec::Vec;

#[unsafe(no_mangle)]
pub fn build(n: u32) -> Vec<u32> {
    let mut v = Vec::with_capacity(n as usize);
    for i in 0..n {
        v.push(i);
    }
    v
}
