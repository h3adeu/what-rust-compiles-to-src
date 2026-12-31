// 不変の束縛と可変の束縛で、生成コードが変わるのかを見る。
#[unsafe(no_mangle)]
pub fn immutable(a: i32, b: i32) -> i32 {
    let s = a.wrapping_add(b);
    s
}

#[unsafe(no_mangle)]
pub fn mutable(a: i32, b: i32) -> i32 {
    let mut s = a;
    s = s.wrapping_add(b);
    s
}
