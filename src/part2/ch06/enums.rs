// enum の判別子と値が、メモリ上でどう同居するかを見る。
use core::mem::size_of;
use core::num::NonZeroU32;

// 値を持たない enum。C の enum に相当する。
pub enum Simple {
    A,
    B,
    C,
}

// 値を持つ enum。タグ付き共用体になる。
pub enum Tagged {
    Nothing,
    Num(u32),
    Pair(u32, u32),
}

#[unsafe(no_mangle)]
pub fn size_simple() -> usize {
    size_of::<Simple>()
}

#[unsafe(no_mangle)]
pub fn size_tagged() -> usize {
    size_of::<Tagged>()
}

#[unsafe(no_mangle)]
pub fn size_ref() -> usize {
    size_of::<&u32>()
}

#[unsafe(no_mangle)]
pub fn size_opt_ref() -> usize {
    size_of::<Option<&u32>>()
}

#[unsafe(no_mangle)]
pub fn size_opt_u32() -> usize {
    size_of::<Option<u32>>()
}

#[unsafe(no_mangle)]
pub fn size_opt_nonzero() -> usize {
    size_of::<Option<NonZeroU32>>()
}

#[unsafe(no_mangle)]
pub fn size_opt_bool() -> usize {
    size_of::<Option<bool>>()
}

#[unsafe(no_mangle)]
pub fn size_opt_opt_bool() -> usize {
    size_of::<Option<Option<bool>>>()
}

// 判別子の読み出しと分岐。
#[unsafe(no_mangle)]
pub fn eval(t: &Tagged) -> u32 {
    match t {
        Tagged::Nothing => 0,
        Tagged::Num(n) => *n,
        Tagged::Pair(a, b) => a.wrapping_add(*b),
    }
}

// Option<&u32> の中身の取り出し。null 判定と同じ形になる。
#[unsafe(no_mangle)]
pub fn unwrap_or_zero(o: Option<&u32>) -> u32 {
    match o {
        Some(r) => *r,
        None => 0,
    }
}
