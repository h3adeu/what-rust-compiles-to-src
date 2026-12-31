// core だけで書いたライブラリ。OS もヒープも前提にしない。
#![no_std]

use core::mem::size_of;

// core にある道具はそのまま使える。
#[unsafe(no_mangle)]
pub fn sum(v: &[u32]) -> u32 {
    v.iter().copied().fold(0u32, u32::wrapping_add)
}

#[unsafe(no_mangle)]
pub fn parse_hex(s: &str) -> Option<u32> {
    u32::from_str_radix(s, 16).ok()
}

#[unsafe(no_mangle)]
pub fn size_result() -> usize {
    size_of::<Result<u32, core::num::ParseIntError>>()
}

// トレイトもジェネリクスもクロージャも core の範囲で動く。
pub trait Sensor {
    fn read(&self) -> u32;
}

#[unsafe(no_mangle)]
pub fn max_reading(sensors: &[&dyn Sensor]) -> u32 {
    sensors.iter().map(|s| s.read()).max().unwrap_or(0)
}
