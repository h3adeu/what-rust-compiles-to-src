// format! と write! が何に展開されるかを見る。
use core::fmt::Write as _;

#[unsafe(no_mangle)]
pub fn make_string(n: u32) -> String {
    format!("n = {n}")
}

#[unsafe(no_mangle)]
pub fn concat_literal() -> String {
    // 書式指定のない結合はマクロ側で畳まれる
    format!("abc{}", "def")
}

// 固定長のバッファに書き込む。ヒープを使わない。
pub struct FixedBuf {
    buf: [u8; 32],
    len: usize,
}

impl core::fmt::Write for FixedBuf {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        if self.len + bytes.len() > self.buf.len() {
            return Err(core::fmt::Error);
        }
        self.buf[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }
}

#[unsafe(no_mangle)]
pub fn write_fixed(dst: &mut FixedBuf, n: u32) -> core::fmt::Result {
    write!(dst, "n = {n}")
}
