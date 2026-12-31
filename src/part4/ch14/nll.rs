// 借用がどこで終わるかを見る。
pub struct Counter {
    pub value: u32,
}

#[unsafe(no_mangle)]
pub fn read_then_write(c: &mut Counter) -> u32 {
    let r = &c.value;      // 共有借用を取る
    let v = *r;            // 最後の使用はここ
    c.value = v.wrapping_add(1); // ここで書き込み。NLL なので通る
    v
}

// 条件分岐で可変参照を選ぶ（a と b は m にムーブされる）。
#[unsafe(no_mangle)]
pub fn max_mut(a: &mut u32, b: &mut u32) -> u32 {
    let m = if *a > *b { a } else { b };
    *m = m.wrapping_add(1);
    *m
}
