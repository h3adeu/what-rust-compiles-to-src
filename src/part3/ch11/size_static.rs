// 単相化でコードがどれだけ増えるかを測るための版。
// 同じジェネリック関数を8つの型で使う。
#![no_std]

pub trait Sensor {
    fn raw(&self) -> u32;
}

macro_rules! define_sensors {
    ($($name:ident = $k:expr),* $(,)?) => {
        $(
            pub struct $name(pub u32);
            impl Sensor for $name {
                fn raw(&self) -> u32 {
                    self.0.wrapping_mul($k).wrapping_add($k)
                }
            }
        )*
    };
}

define_sensors!(S1 = 3, S2 = 5, S3 = 7, S4 = 11, S5 = 13, S6 = 17, S7 = 19, S8 = 23);

pub fn average<T: Sensor>(items: &[T]) -> u32 {
    let mut sum = 0u32;
    for it in items {
        sum = sum.wrapping_add(it.raw());
    }
    if items.is_empty() { 0 } else { sum / items.len() as u32 }
}

#[unsafe(no_mangle)]
pub fn run(a: &[S1], b: &[S2], c: &[S3], d: &[S4], e: &[S5], f: &[S6], g: &[S7], h: &[S8]) -> u32 {
    average(a)
        .wrapping_add(average(b))
        .wrapping_add(average(c))
        .wrapping_add(average(d))
        .wrapping_add(average(e))
        .wrapping_add(average(f))
        .wrapping_add(average(g))
        .wrapping_add(average(h))
}
