// Rc と Arc の参照カウント操作を見る。
use std::rc::Rc;
use std::sync::Arc;

#[unsafe(no_mangle)]
pub fn rc_clone(r: &Rc<u64>) -> Rc<u64> {
    Rc::clone(r)
}

#[unsafe(no_mangle)]
pub fn arc_clone(a: &Arc<u64>) -> Arc<u64> {
    Arc::clone(a)
}

#[unsafe(no_mangle)]
pub fn rc_drop(r: Rc<u64>) {
    drop(r);
}

#[unsafe(no_mangle)]
pub fn arc_drop(a: Arc<u64>) {
    drop(a);
}

#[unsafe(no_mangle)]
pub fn rc_read(r: &Rc<u64>) -> u64 {
    **r
}
