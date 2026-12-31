// match がどんな命令列になるかを見る。
// 値の分布によって、二分探索にも飛び先表にもなる。

// 連続した小さい値で、返す値が等差。
#[unsafe(no_mangle)]
pub fn dense(n: u32) -> u32 {
    match n {
        0 => 10,
        1 => 20,
        2 => 30,
        3 => 40,
        4 => 50,
        5 => 60,
        6 => 70,
        7 => 80,
        _ => 0,
    }
}

// 散らばった値。比較を木の形に並べた二分探索になる。
#[unsafe(no_mangle)]
pub fn sparse(n: u32) -> u32 {
    match n {
        1 => 10,
        100 => 20,
        10000 => 30,
        1000000 => 40,
        _ => 0,
    }
}

// 範囲パターン。
#[unsafe(no_mangle)]
pub fn classify(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => 1,
        b'a'..=b'z' => 2,
        b'A'..=b'Z' => 3,
        _ => 0,
    }
}

// ガード付き。条件がパターンの判定に加わる。
#[unsafe(no_mangle)]
pub fn guarded(n: i32, limit: i32) -> u32 {
    match n {
        x if x < 0 => 0,
        x if x > limit => 1,
        _ => 2,
    }
}

// アームごとに違う計算をする場合。飛び先表になる。
#[unsafe(no_mangle)]
pub fn dispatch(n: u32, x: u32) -> u32 {
    match n {
        0 => x.wrapping_add(1),
        1 => x.wrapping_mul(3),
        2 => x >> 2,
        3 => x.rotate_left(5),
        4 => x ^ 0xffff,
        5 => x.wrapping_sub(7),
        6 => x.count_ones(),
        7 => x.leading_zeros(),
        _ => 0,
    }
}
