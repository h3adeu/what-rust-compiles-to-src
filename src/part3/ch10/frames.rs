// プロローグとエピローグ、呼び出し先が保存するレジスタを見る。

#[inline(never)]
fn callee(x: u64) -> u64 {
    x.wrapping_mul(3)
}

// 呼び出しをまたいで値を保持する。呼び出し先保存レジスタが要る。
#[unsafe(no_mangle)]
pub fn keeps_values(a: u64, b: u64) -> u64 {
    let x = callee(a);
    let y = callee(b);
    x.wrapping_add(y)
}

// 他の関数を呼ばない関数。プロローグが要らない。
#[unsafe(no_mangle)]
pub fn leaf(a: u64) -> u64 {
    a.wrapping_mul(5).wrapping_add(1)
}

// 末尾呼び出し。
#[unsafe(no_mangle)]
pub fn tail(a: u64) -> u64 {
    callee(a)
}

// 再帰。末尾再帰ならループになる。
#[unsafe(no_mangle)]
pub fn fact_tail(n: u64, acc: u64) -> u64 {
    if n <= 1 {
        acc
    } else {
        fact_tail(n - 1, acc.wrapping_mul(n))
    }
}

// 末尾でない再帰。
#[unsafe(no_mangle)]
pub fn fact_plain(n: u64) -> u64 {
    if n <= 1 {
        1
    } else {
        n.wrapping_mul(fact_plain(n - 1))
    }
}
