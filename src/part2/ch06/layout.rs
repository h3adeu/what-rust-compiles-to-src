// 構造体のレイアウトを、生成コードの即値として確かめる。
// size_of / align_of / offset_of はコンパイル時に決まるので、
// 関数の戻り値がそのまま定数として現れる。
use core::mem::{align_of, offset_of, size_of};

// 既定のレイアウト。コンパイラがフィールドを並べ替えてよい。
pub struct Mixed {
    pub a: u8,
    pub b: u32,
    pub c: u8,
    pub d: u64,
}

// C と同じ並びを強制したレイアウト。
#[repr(C)]
pub struct MixedC {
    pub a: u8,
    pub b: u32,
    pub c: u8,
    pub d: u64,
}

// 詰めたレイアウト。アラインメントを無視する。
#[repr(packed)]
pub struct MixedPacked {
    pub a: u8,
    pub b: u32,
    pub c: u8,
    pub d: u64,
}

#[unsafe(no_mangle)]
pub fn size_mixed() -> usize {
    size_of::<Mixed>()
}

#[unsafe(no_mangle)]
pub fn align_mixed() -> usize {
    align_of::<Mixed>()
}

#[unsafe(no_mangle)]
pub fn size_mixed_c() -> usize {
    size_of::<MixedC>()
}

#[unsafe(no_mangle)]
pub fn size_mixed_packed() -> usize {
    size_of::<MixedPacked>()
}

#[unsafe(no_mangle)]
pub fn offsets_mixed() -> [usize; 4] {
    [
        offset_of!(Mixed, a),
        offset_of!(Mixed, b),
        offset_of!(Mixed, c),
        offset_of!(Mixed, d),
    ]
}

#[unsafe(no_mangle)]
pub fn offsets_mixed_c() -> [usize; 4] {
    [
        offset_of!(MixedC, a),
        offset_of!(MixedC, b),
        offset_of!(MixedC, c),
        offset_of!(MixedC, d),
    ]
}

// フィールドの読み出しが、どのオフセットになるか。
#[unsafe(no_mangle)]
pub fn read_b(m: &Mixed) -> u32 {
    m.b
}

#[unsafe(no_mangle)]
pub fn read_b_c(m: &MixedC) -> u32 {
    m.b
}
