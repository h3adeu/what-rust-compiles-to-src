// i32 どうしの加算。デバッグとリリースで生成コードが変わることを見るための最小例。
#[unsafe(no_mangle)]
pub fn add_i32(a: i32, b: i32) -> i32 {
    a + b
}
