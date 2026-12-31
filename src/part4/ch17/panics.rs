// panic! が何を生むか、FFI 境界で何が起きるかを見る。

#[unsafe(no_mangle)]
pub fn always_panic() -> u32 {
    panic!("something went wrong");
}

#[unsafe(no_mangle)]
pub fn unwrap_option(o: Option<u32>) -> u32 {
    o.unwrap()
}

#[unsafe(no_mangle)]
pub fn expect_option(o: Option<u32>) -> u32 {
    o.expect("値があるはず")
}

#[unsafe(no_mangle)]
pub fn unwrap_or_zero(o: Option<u32>) -> u32 {
    o.unwrap_or(0)
}

// C から呼ばれる関数。パニックが境界を越えると中断される。
#[unsafe(no_mangle)]
pub extern "C" fn c_callable(x: u32) -> u32 {
    if x == 0 {
        panic!("zero is not allowed");
    }
    x.wrapping_mul(2)
}

// パニックを捕まえて境界を越えさせない形。
#[unsafe(no_mangle)]
pub extern "C" fn c_callable_safe(x: u32) -> i64 {
    match std::panic::catch_unwind(|| {
        if x == 0 {
            panic!("zero is not allowed");
        }
        x.wrapping_mul(2)
    }) {
        Ok(v) => v as i64,
        Err(_) => -1,
    }
}
