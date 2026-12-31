// 静的ディスパッチと動的ディスパッチを並べて比べる。
use core::mem::size_of;

pub trait Shape {
    fn area(&self) -> u32;
}

pub struct Square(pub u32);
pub struct Rect(pub u32, pub u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0.wrapping_mul(self.0)
    }
}

impl Shape for Rect {
    fn area(&self) -> u32 {
        self.0.wrapping_mul(self.1)
    }
}

// 静的ディスパッチ。型ごとに実体が作られる。
// ジェネリック関数に #[unsafe(no_mangle)] は付けられない。実体が複数になるため。
pub fn total_static<S: Shape>(shapes: &[S]) -> u32 {
    let mut sum = 0u32;
    for s in shapes {
        sum = sum.wrapping_add(s.area());
    }
    sum
}

// 呼び出し側。Square 版と Rect 版の2つが作られる。
#[unsafe(no_mangle)]
pub fn call_squares(v: &[Square]) -> u32 {
    total_static(v)
}

#[unsafe(no_mangle)]
pub fn call_rects(v: &[Rect]) -> u32 {
    total_static(v)
}

// 動的ディスパッチ。実体はひとつ。
#[unsafe(no_mangle)]
pub fn total_dyn(shapes: &[&dyn Shape]) -> u32 {
    let mut sum = 0u32;
    for s in shapes {
        sum = sum.wrapping_add(s.area());
    }
    sum
}

// 単発の呼び出しで比べる。
#[unsafe(no_mangle)]
pub fn one_static(s: &Square) -> u32 {
    s.area()
}

#[unsafe(no_mangle)]
pub fn one_dyn(s: &dyn Shape) -> u32 {
    s.area()
}

#[unsafe(no_mangle)]
pub fn size_ref_concrete() -> usize {
    size_of::<&Square>()
}

#[unsafe(no_mangle)]
pub fn size_ref_dyn() -> usize {
    size_of::<&dyn Shape>()
}

#[unsafe(no_mangle)]
pub fn size_box_dyn() -> usize {
    size_of::<Box<dyn Shape>>()
}

// 具体型から &dyn Shape への変換。ここで vtable が生成される。
#[unsafe(no_mangle)]
pub fn as_dyn(s: &Square) -> &dyn Shape {
    s
}

#[unsafe(no_mangle)]
pub fn via_dyn(s: &Square) -> u32 {
    as_dyn(s).area()
}
