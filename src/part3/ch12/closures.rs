// クロージャが何をキャプチャし、どれだけの大きさになるかを見る。
use core::mem::size_of_val;

// 何もキャプチャしないクロージャ。
#[unsafe(no_mangle)]
pub fn size_capture_none() -> usize {
    let f = |x: u32| x.wrapping_add(1);
    size_of_val(&f)
}

// 参照でキャプチャする。
#[unsafe(no_mangle)]
pub fn size_capture_ref(v: &[u32]) -> usize {
    let f = || v.len();
    size_of_val(&f)
}

// 値ごとキャプチャする（u32 ひとつ）。
#[unsafe(no_mangle)]
pub fn size_capture_value(n: u32) -> usize {
    let f = move |x: u32| x.wrapping_add(n);
    size_of_val(&f)
}

// 値を2つキャプチャする。
#[unsafe(no_mangle)]
pub fn size_capture_two(a: u64, b: u64) -> usize {
    let f = move || a.wrapping_add(b);
    size_of_val(&f)
}

// クロージャを受け取る関数。ジェネリックなので単相化される。
pub fn apply<F: Fn(u32) -> u32>(f: F, x: u32) -> u32 {
    f(x)
}

#[unsafe(no_mangle)]
pub fn use_apply(x: u32, k: u32) -> u32 {
    apply(move |v| v.wrapping_mul(k), x)
}

// 関数ポインタとして渡す。キャプチャがなければ変換できる。
#[unsafe(no_mangle)]
pub fn as_fn_pointer() -> fn(u32) -> u32 {
    |x| x.wrapping_add(1)
}

// dyn Fn で受け取る。動的ディスパッチになる。
#[unsafe(no_mangle)]
pub fn apply_dyn(f: &dyn Fn(u32) -> u32, x: u32) -> u32 {
    f(x)
}

// FnMut は状態を書き換える。
#[unsafe(no_mangle)]
pub fn counter_sum(n: u32) -> u32 {
    let mut total = 0u32;
    let mut add = |x: u32| total = total.wrapping_add(x);
    for i in 0..n {
        add(i);
    }
    total
}
