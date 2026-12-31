// 借用検査を通ったコードと、検査のないコードが同じ命令になるかを見る。

pub struct Buffer {
    pub data: [u32; 16],
    pub len: usize,
}

// 安全な借用で書いた版。ライフタイム注釈つき。
#[unsafe(no_mangle)]
pub fn head_safe<'a>(b: &'a Buffer) -> &'a [u32] {
    &b.data[..b.len]
}

// 注釈を省いた版。省略規則で同じ意味になる。
#[unsafe(no_mangle)]
pub fn head_elided(b: &Buffer) -> &[u32] {
    &b.data[..b.len]
}

// 生ポインタで書いた版。検査はない。
#[unsafe(no_mangle)]
pub unsafe fn head_raw(b: *const Buffer) -> (*const u32, usize) {
    unsafe { ((*b).data.as_ptr(), (*b).len) }
}

// 可変借用で書き換える。
#[unsafe(no_mangle)]
pub fn fill_safe(b: &mut Buffer, v: u32) {
    for i in 0..b.len.min(16) {
        b.data[i] = v;
    }
}

// 2つの借用を同時に持つ。分割して取る。
#[unsafe(no_mangle)]
pub fn split_and_sum(s: &mut [u32]) -> u32 {
    let (a, b) = s.split_at_mut(s.len() / 2);
    a[0] = 1;
    b[0] = 2;
    a[0].wrapping_add(b[0])
}

// 同じ処理を参照と生ポインタで書き、借用のコストだけを比べる。
#[unsafe(no_mangle)]
pub fn add_safe(a: &u32, b: &u32) -> u32 {
    (*a).wrapping_add(*b)
}

#[unsafe(no_mangle)]
pub unsafe fn add_raw(a: *const u32, b: *const u32) -> u32 {
    unsafe { (*a).wrapping_add(*b) }
}

// ライフタイム注釈の書き方が違う2つの版。どちらも省略はできない。
#[unsafe(no_mangle)]
pub fn longest_explicit<'a>(x: &'a [u32], y: &'a [u32]) -> &'a [u32] {
    if x.len() > y.len() { x } else { y }
}

#[unsafe(no_mangle)]
pub fn longest_elided<'a, 'b: 'a>(x: &'a [u32], y: &'b [u32]) -> &'a [u32] {
    if x.len() > y.len() { x } else { y }
}
