// シャドーイングとブロック式が生成コードに残るかを見る。
#[unsafe(no_mangle)]
pub fn shadowed(a: i64) -> i64 {
    let x = a.wrapping_add(1);
    let x = x.wrapping_mul(2);
    let x = x.wrapping_sub(3);
    x
}

#[unsafe(no_mangle)]
pub fn block_value(a: i64) -> i64 {
    let y = {
        let t = a.wrapping_mul(a);
        t.wrapping_add(1)
    };
    y
}
