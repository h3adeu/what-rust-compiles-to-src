// Option と Result のレイアウトと、? の展開を見る。
use core::mem::size_of;
use core::num::NonZeroU32;

#[derive(Debug)]
pub struct ParseError;

#[unsafe(no_mangle)]
pub fn size_result_u32_unit() -> usize {
    size_of::<Result<u32, ()>>()
}

#[unsafe(no_mangle)]
pub fn size_result_u32_err() -> usize {
    size_of::<Result<u32, ParseError>>()
}

#[unsafe(no_mangle)]
pub fn size_result_nonzero() -> usize {
    size_of::<Result<NonZeroU32, ParseError>>()
}

#[unsafe(no_mangle)]
pub fn size_result_ref() -> usize {
    size_of::<Result<&'static u32, ParseError>>()
}

#[unsafe(no_mangle)]
pub fn size_result_u32_u32() -> usize {
    size_of::<Result<u32, u32>>()
}

// ? の展開を見る。
#[inline(never)]
fn step(x: u32) -> Result<u32, ParseError> {
    if x == 0 { Err(ParseError) } else { Ok(x.wrapping_mul(2)) }
}

#[unsafe(no_mangle)]
pub fn chained(x: u32) -> Result<u32, ParseError> {
    let a = step(x)?;
    let b = step(a)?;
    Ok(a.wrapping_add(b))
}

// ? を使わずに書いた版。
#[unsafe(no_mangle)]
pub fn chained_manual(x: u32) -> Result<u32, ParseError> {
    let a = match step(x) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    let b = match step(a) {
        Ok(v) => v,
        Err(e) => return Err(e),
    };
    Ok(a.wrapping_add(b))
}

// Option に対する ?。
#[unsafe(no_mangle)]
pub fn opt_chain(v: &[u32]) -> Option<u32> {
    let first = v.first()?;
    let last = v.last()?;
    Some(first.wrapping_add(*last))
}
