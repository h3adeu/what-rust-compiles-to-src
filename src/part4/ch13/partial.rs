// 部分ムーブとフィールド単位の所有権を見る。
pub struct Pair {
    pub left: String,
    pub right: String,
}

#[inline(never)]
fn take(s: String) -> usize {
    s.len()
}

// 片方のフィールドだけをムーブする。
#[unsafe(no_mangle)]
pub fn move_one_field(p: Pair) -> usize {
    let l = p.left;      // left だけ所有権が移る
    let n = take(l);
    n.wrapping_add(p.right.len()) // right はまだ使える
}

// 分解してそれぞれ受け取る。
#[unsafe(no_mangle)]
pub fn destructure(p: Pair) -> usize {
    let Pair { left, right } = p;
    take(left).wrapping_add(take(right))
}
