// async fn が状態機械に変換されることを、サイズから見る。
// 実行器は用意せず、生成される型の大きさだけを確かめる。
use core::future::Future;
use core::mem::size_of_val;

async fn nothing() {}

async fn one_await() {
    nothing().await;
}

// await をまたいで生き残る値が多いほど、状態機械は大きくなる。
async fn holds_values() {
    let a: u64 = 1;
    let b: u64 = 2;
    nothing().await;
    let _ = a.wrapping_add(b);
    nothing().await;
}

async fn holds_array() {
    let buf = [0u8; 256];
    nothing().await;
    let _ = buf[0];
}

#[unsafe(no_mangle)]
pub fn size_nothing() -> usize {
    size_of_val(&nothing())
}

#[unsafe(no_mangle)]
pub fn size_one_await() -> usize {
    size_of_val(&one_await())
}

#[unsafe(no_mangle)]
pub fn size_holds_values() -> usize {
    size_of_val(&holds_values())
}

#[unsafe(no_mangle)]
pub fn size_holds_array() -> usize {
    size_of_val(&holds_array())
}

// Future はトレイト。poll を呼ぶのは実行器の仕事。
#[unsafe(no_mangle)]
pub fn is_future() -> bool {
    fn assert_future<F: Future>(_: &F) {}
    let f = nothing();
    assert_future(&f);
    true
}
