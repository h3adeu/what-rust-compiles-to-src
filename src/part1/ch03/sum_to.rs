// 1 から n までの総和を素直なループで求める。
// 最適化レベルごとに生成コードがどう変わるかを見るための題材。
#[unsafe(no_mangle)]
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0u32;
    let mut i = 1u32;
    while i <= n {
        total = total.wrapping_add(i);
        i += 1;
    }
    total
}
