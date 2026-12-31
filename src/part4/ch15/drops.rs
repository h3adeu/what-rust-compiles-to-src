// デストラクタが挿入される位置を見る。
// 副作用を観測できるように、外部関数を呼ぶ形にしてある。
unsafe extern "C" {
    fn notify(id: u32);
}

pub struct Guard(pub u32);

impl Drop for Guard {
    fn drop(&mut self) {
        unsafe { notify(self.0) };
    }
}

// スコープを抜けるときに呼ばれる。
#[unsafe(no_mangle)]
pub fn simple() {
    let _a = Guard(1);
}

// 2つある場合の順序。
#[unsafe(no_mangle)]
pub fn two_guards() {
    let _a = Guard(1);
    let _b = Guard(2);
}

// 内側のブロックで先に解放される。
#[unsafe(no_mangle)]
pub fn nested() {
    let _a = Guard(1);
    {
        let _b = Guard(2);
    }
    unsafe { notify(99) };
}

// 早期 return がある場合。
#[unsafe(no_mangle)]
pub fn early_return(flag: bool) -> u32 {
    let _a = Guard(1);
    if flag {
        return 10;
    }
    let _b = Guard(2);
    20
}

// 条件によってムーブされる場合。ドロップフラグが要るか。
#[inline(never)]
fn consume(g: Guard) -> u32 {
    g.0
}

#[unsafe(no_mangle)]
pub fn conditional_move(flag: bool) -> u32 {
    let a = Guard(1);
    if flag {
        return consume(a);
    }
    5
}

// ムーブされたかが経路で変わる場合。opt-level=0 ではドロップの要否をフラグで記録する。
#[unsafe(no_mangle)]
pub fn drop_flag_needed(flag: bool) -> u32 {
    let a = Guard(1);
    let mut total = 0u32;
    if flag {
        total = total.wrapping_add(consume(a));
    }
    total
}

// パニックしうる呼び出しをまたいで Guard を持つ。
#[inline(never)]
fn may_panic(v: &[u32], i: usize) -> u32 {
    v[i]
}

#[unsafe(no_mangle)]
pub fn guard_across_panic(v: &[u32], i: usize) -> u32 {
    let _a = Guard(1);
    may_panic(v, i)
}
