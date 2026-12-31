// 参照と生ポインタが、生成コードの上で同じものかを見る。
use core::mem::size_of;
use core::ptr::NonNull;

#[unsafe(no_mangle)]
pub fn read_ref(r: &u32) -> u32 {
    *r
}

#[unsafe(no_mangle)]
pub fn write_ref(r: &mut u32, v: u32) {
    *r = v;
}

#[unsafe(no_mangle)]
pub unsafe fn read_raw(p: *const u32) -> u32 {
    unsafe { *p }
}

#[unsafe(no_mangle)]
pub unsafe fn write_raw(p: *mut u32, v: u32) {
    unsafe { *p = v };
}

// 2つの参照を経由した加算。エイリアスしないという前提が効くか。
#[unsafe(no_mangle)]
pub fn add_through_refs(a: &mut u32, b: &u32) {
    *a = a.wrapping_add(*b);
    *a = a.wrapping_add(*b);
}

#[unsafe(no_mangle)]
pub unsafe fn add_through_raw(a: *mut u32, b: *const u32) {
    unsafe {
        *a = (*a).wrapping_add(*b);
        *a = (*a).wrapping_add(*b);
    }
}

#[unsafe(no_mangle)]
pub fn size_ref() -> usize {
    size_of::<&u32>()
}

#[unsafe(no_mangle)]
pub fn size_raw() -> usize {
    size_of::<*const u32>()
}

#[unsafe(no_mangle)]
pub fn size_nonnull() -> usize {
    size_of::<NonNull<u32>>()
}

#[unsafe(no_mangle)]
pub fn size_opt_nonnull() -> usize {
    size_of::<Option<NonNull<u32>>>()
}

#[unsafe(no_mangle)]
pub fn size_slice_ref() -> usize {
    size_of::<&[u32]>()
}

#[unsafe(no_mangle)]
pub fn size_str_ref() -> usize {
    size_of::<&str>()
}
