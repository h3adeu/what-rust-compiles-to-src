// unsafe が生成コードに何をするか（あるいは、しないか）を見る。
#![no_std]

// 安全な添字アクセス。境界検査あり。
#[unsafe(no_mangle)]
pub fn sum_checked(v: &[u32], n: usize) -> u32 {
    let mut total = 0u32;
    for i in 0..n {
        total = total.wrapping_add(v[i]);
    }
    total
}

// 検査を省いた版。呼び出し側が n <= v.len() を保証する。
#[unsafe(no_mangle)]
pub unsafe fn sum_unchecked(v: &[u32], n: usize) -> u32 {
    let mut total = 0u32;
    for i in 0..n {
        total = total.wrapping_add(unsafe { *v.get_unchecked(i) });
    }
    total
}

// 参照で受けて安全に読む版と、生ポインタで受けて unsafe ブロックで読む版。計算は同じ。
#[unsafe(no_mangle)]
pub fn safe_add(a: &u32, b: &u32) -> u32 {
    (*a).wrapping_add(*b)
}

#[unsafe(no_mangle)]
pub unsafe fn unsafe_add(a: *const u32, b: *const u32) -> u32 {
    unsafe { (*a).wrapping_add(*b) }
}

// 規則を守っている限り、最適化の前提は変わらない。
#[unsafe(no_mangle)]
pub fn two_muts(a: &mut u32, b: &mut u32) {
    *a = 1;
    *b = 2;
    *a = *a + 10; // a と b は別物なので 11 になる
}
