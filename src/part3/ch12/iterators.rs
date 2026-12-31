// イテレータの連鎖と、手書きのループを比べる。

// 手書きのループ。
#[unsafe(no_mangle)]
pub fn hand_written(v: &[u32]) -> u32 {
    let mut total = 0u32;
    let mut i = 0;
    while i < v.len() {
        let x = v[i];
        if x % 2 == 0 {
            total = total.wrapping_add(x.wrapping_mul(3));
        }
        i += 1;
    }
    total
}

// イテレータの連鎖。
#[unsafe(no_mangle)]
pub fn iterator_chain(v: &[u32]) -> u32 {
    v.iter()
        .copied()
        .filter(|x| x % 2 == 0)
        .map(|x| x.wrapping_mul(3))
        .fold(0u32, u32::wrapping_add)
}

// zip を挟んだ場合。
#[unsafe(no_mangle)]
pub fn dot_product(a: &[u32], b: &[u32]) -> u32 {
    a.iter()
        .zip(b.iter())
        .map(|(x, y)| x.wrapping_mul(*y))
        .fold(0u32, u32::wrapping_add)
}

// 途中で打ち切る。
#[unsafe(no_mangle)]
pub fn first_big(v: &[u32]) -> Option<u32> {
    v.iter().copied().find(|&x| x > 1000)
}

// 集める。確保が入る。
#[unsafe(no_mangle)]
pub fn collect_doubled(v: &[u32]) -> Vec<u32> {
    v.iter().map(|x| x.wrapping_mul(2)).collect()
}
