// ループの3つの書き方が、同じ命令列になるかを見る。
#[unsafe(no_mangle)]
pub fn sum_for(n: u32) -> u32 {
    let mut total = 0u32;
    for i in 0..n {
        total = total.wrapping_add(i);
    }
    total
}

#[unsafe(no_mangle)]
pub fn sum_while(n: u32) -> u32 {
    let mut total = 0u32;
    let mut i = 0u32;
    while i < n {
        total = total.wrapping_add(i);
        i += 1;
    }
    total
}

#[unsafe(no_mangle)]
pub fn sum_loop(n: u32) -> u32 {
    let mut total = 0u32;
    let mut i = 0u32;
    loop {
        if i >= n {
            break;
        }
        total = total.wrapping_add(i);
        i += 1;
    }
    total
}

// loop は値を返せる。
#[unsafe(no_mangle)]
pub fn first_multiple(start: u32, k: u32) -> u32 {
    let mut i = start;
    loop {
        if k != 0 && i % k == 0 {
            break i;
        }
        i = i.wrapping_add(1);
    }
}

// ラベル付きブロックから値を持って抜ける。
// `break 'label 値` が使えるのは loop とラベル付きブロックだけで、for では使えない。
#[unsafe(no_mangle)]
pub fn find_pair(a: &[u32], b: &[u32], target: u32) -> u32 {
    'outer: {
        for &x in a {
            for &y in b {
                if x.wrapping_add(y) == target {
                    break 'outer x;
                }
            }
        }
        0
    }
}
