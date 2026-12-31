// シンボル名がどう修飾されるかを見るための例。
pub fn plain(x: i32) -> i32 {
    x + 1
}

pub mod inner {
    pub fn nested(x: i32) -> i32 {
        x + 2
    }
}

pub fn generic<T: Copy>(x: T) -> T {
    x
}

// ジェネリック関数は、使われた型ごとに実体が作られる。
pub fn callers() -> (i32, u8) {
    (generic(1i32), generic(2u8))
}
