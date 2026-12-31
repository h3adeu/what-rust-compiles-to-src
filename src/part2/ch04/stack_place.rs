// 変数がレジスタに載るか、スタックに置かれるかの分かれ目を見る。
#[unsafe(no_mangle)]
pub fn no_address(a: i64) -> i64 {
    let x = a.wrapping_add(1);
    x.wrapping_mul(2)
}

#[inline(never)]
fn double_ref(r: &i64) -> i64 {
    r.wrapping_mul(2)
}

#[unsafe(no_mangle)]
pub fn takes_address(a: i64) -> i64 {
    let x = a.wrapping_add(1);
    double_ref(&x)
}
