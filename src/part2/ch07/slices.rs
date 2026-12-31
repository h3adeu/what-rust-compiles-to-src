// スライスが（ポインタ, 長さ）の2ワードであることを見る。
#[unsafe(no_mangle)]
pub fn slice_len(s: &[u32]) -> usize {
    s.len()
}

#[unsafe(no_mangle)]
pub fn slice_first(s: &[u32]) -> u32 {
    s[0]
}

// 添字ループ。境界検査が消えるか。
#[unsafe(no_mangle)]
pub fn sum_index(s: &[u32]) -> u32 {
    let mut total = 0u32;
    let mut i = 0;
    while i < s.len() {
        total = total.wrapping_add(s[i]);
        i += 1;
    }
    total
}

// イテレータ。そもそも添字を使わない。
#[unsafe(no_mangle)]
pub fn sum_iter(s: &[u32]) -> u32 {
    let mut total = 0u32;
    for &v in s {
        total = total.wrapping_add(v);
    }
    total
}

// 長さを外から受け取る形。検査は入口の1回だけ残る。
#[unsafe(no_mangle)]
pub fn sum_n(s: &[u32], n: usize) -> u32 {
    let mut total = 0u32;
    let mut i = 0;
    while i < n {
        total = total.wrapping_add(s[i]);
        i += 1;
    }
    total
}

// 先に長さを確かめておく形。
#[unsafe(no_mangle)]
pub fn sum_first4(s: &[u32]) -> u32 {
    let head = &s[..4];
    head[0]
        .wrapping_add(head[1])
        .wrapping_add(head[2])
        .wrapping_add(head[3])
}

// 範囲外を値で返す形。
#[unsafe(no_mangle)]
pub fn get_or_zero(s: &[u32], i: usize) -> u32 {
    match s.get(i) {
        Some(&v) => v,
        None => 0,
    }
}
