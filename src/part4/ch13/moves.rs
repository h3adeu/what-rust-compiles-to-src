// ムーブが実行時に何を生むかを見る。
pub struct Big {
    pub data: [u64; 8], // 64 バイト
}

#[inline(never)]
fn consume(b: Big) -> u64 {
    b.data[0]
}

// 変数から変数へのムーブ。
#[unsafe(no_mangle)]
pub fn move_local(b: Big) -> u64 {
    let c = b;
    c.data[0]
}

// 関数へ渡すムーブ。
#[unsafe(no_mangle)]
pub fn move_to_callee(b: Big) -> u64 {
    consume(b)
}

// 受け取ってそのまま返す。
#[unsafe(no_mangle)]
pub fn move_through(b: Big) -> Big {
    b
}

// String のムーブ。3ワードの構造体。
#[unsafe(no_mangle)]
pub fn move_string(s: String) -> String {
    let t = s;
    t
}

// Copy 型の代入。元も使える。
#[unsafe(no_mangle)]
pub fn copy_u64(a: u64) -> u64 {
    let b = a;
    a.wrapping_add(b)
}

// Copy を実装した構造体。
#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[unsafe(no_mangle)]
pub fn copy_point(p: Point) -> i32 {
    let q = p;
    p.x.wrapping_add(q.y)
}
