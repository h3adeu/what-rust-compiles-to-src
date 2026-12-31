// Vec の内部構造と再確保を見る。
use core::mem::size_of;

#[unsafe(no_mangle)]
pub fn size_vec() -> usize {
    size_of::<Vec<u32>>()
}

#[unsafe(no_mangle)]
pub fn vec_len(v: &Vec<u32>) -> usize {
    v.len()
}

#[unsafe(no_mangle)]
pub fn vec_push(v: &mut Vec<u32>, x: u32) {
    v.push(x);
}

// 容量を確保してから詰める。再確保が起きない。
#[unsafe(no_mangle)]
pub fn build_reserved(n: usize) -> Vec<u32> {
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push(i as u32);
    }
    v
}

// 確保しないで詰める。何度も再確保される。
#[unsafe(no_mangle)]
pub fn build_plain(n: usize) -> Vec<u32> {
    let mut v = Vec::new();
    for i in 0..n {
        v.push(i as u32);
    }
    v
}
