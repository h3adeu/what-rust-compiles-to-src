// if が分岐になるか、条件付き移動になるかを見る。
#[unsafe(no_mangle)]
pub fn max_of(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}

// インライン化しない関数を分岐先で呼ぶと、分岐が残る。
#[inline(never)]
fn expensive(x: i32) -> i32 {
    x.wrapping_mul(31)
}

#[unsafe(no_mangle)]
pub fn cond_call(a: i32, b: i32) -> i32 {
    if a > b { expensive(a) } else { b }
}

// 条件が bool の値そのもの。
#[unsafe(no_mangle)]
pub fn select(flag: bool, a: u32, b: u32) -> u32 {
    if flag { a } else { b }
}

// 短絡評価。左が偽なら右を評価しない、という意味を持つ。
#[unsafe(no_mangle)]
pub fn both(a: u32, b: u32) -> bool {
    a > 10 && b > 10
}

// ビット AND。両辺を必ず評価する。&& と命令が変わるかを比べる。
#[unsafe(no_mangle)]
pub fn both_nobranch(a: u32, b: u32) -> bool {
    (a > 10) & (b > 10)
}
