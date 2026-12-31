// &str と String の構造の違いを見る。
use core::mem::size_of;

#[unsafe(no_mangle)]
pub fn size_str_ref() -> usize {
    size_of::<&str>()
}

#[unsafe(no_mangle)]
pub fn size_string() -> usize {
    size_of::<String>()
}

#[unsafe(no_mangle)]
pub fn size_vec() -> usize {
    size_of::<Vec<u8>>()
}

// バイト数を返す。長さはポインタの隣にある。
#[unsafe(no_mangle)]
pub fn byte_len(s: &str) -> usize {
    s.len()
}

// 文字数を数える。バイト列を走査する必要がある。
#[unsafe(no_mangle)]
pub fn char_count(s: &str) -> usize {
    s.chars().count()
}

// 先頭バイトの取り出し。
#[unsafe(no_mangle)]
pub fn first_byte(s: &str) -> u8 {
    s.as_bytes()[0]
}

// ASCII だけを想定した大文字化。バイト単位で済む。
#[unsafe(no_mangle)]
pub fn upper_ascii(b: u8) -> u8 {
    b.to_ascii_uppercase()
}

// 静的な文字列リテラルを返す。
#[unsafe(no_mangle)]
pub fn literal() -> &'static str {
    "hello"
}
