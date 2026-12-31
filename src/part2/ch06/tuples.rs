// タプルと配列が、メモリ上でどう並ぶかを見る。
use core::mem::size_of;

#[unsafe(no_mangle)]
pub fn size_tuple() -> usize {
    size_of::<(u8, u32, u8)>()
}

#[unsafe(no_mangle)]
pub fn size_array() -> usize {
    size_of::<[u32; 8]>()
}

#[unsafe(no_mangle)]
pub fn size_nested() -> usize {
    size_of::<[(u8, u32); 3]>()
}

// 配列の添字アクセス。定数の添字と変数の添字で差が出る。
#[unsafe(no_mangle)]
pub fn get_const(a: &[u32; 8]) -> u32 {
    a[3]
}

#[unsafe(no_mangle)]
pub fn get_var(a: &[u32; 8], i: usize) -> u32 {
    a[i]
}

#[unsafe(no_mangle)]
pub fn sum_array(a: &[u32; 4]) -> u32 {
    a[0]
        .wrapping_add(a[1])
        .wrapping_add(a[2])
        .wrapping_add(a[3])
}

// 小さいタプルは戻り値としてレジスタに載る。
#[unsafe(no_mangle)]
pub fn split(v: u64) -> (u32, u32) {
    (v as u32, (v >> 32) as u32)
}
