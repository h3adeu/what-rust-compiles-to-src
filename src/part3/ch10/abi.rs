// 呼び出し規約を確かめる。引数と戻り値がどこに載るか。

// 引数6つまではレジスタに載る。
#[unsafe(no_mangle)]
pub fn args6(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64) -> u64 {
    a ^ b ^ c ^ d ^ e ^ f
}

// 7つめ以降はスタックに積まれる。
#[unsafe(no_mangle)]
pub fn args8(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64) -> u64 {
    a ^ b ^ c ^ d ^ e ^ f ^ g ^ h
}

// 整数と浮動小数点は別々に数える。
#[unsafe(no_mangle)]
pub fn mixed_args(a: u64, x: f64, b: u64, y: f64) -> f64 {
    (a.wrapping_add(b)) as f64 + x + y
}

// 戻り値: 8バイトまではレジスタ1本。
#[unsafe(no_mangle)]
pub fn ret8() -> u64 {
    0x1122334455667788
}

// スカラー2つの組（16バイトまで）はレジスタ2本。
#[unsafe(no_mangle)]
pub fn ret16() -> (u64, u64) {
    (1, 2)
}

// 16バイトを超えると隠れ引数になる（Rust の規約ではフィールド3つ以上なら16バイト以下でも）。
pub struct Big {
    pub a: u64,
    pub b: u64,
    pub c: u64,
}

#[unsafe(no_mangle)]
pub fn ret24() -> Big {
    Big { a: 1, b: 2, c: 3 }
}

#[unsafe(no_mangle)]
pub fn use_ret24() -> u64 {
    let v = ret24();
    v.a ^ v.b ^ v.c
}
