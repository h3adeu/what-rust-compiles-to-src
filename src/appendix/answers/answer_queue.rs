// 付録F 課題3 の解答: 排他区間ごしに使うリングバッファ。
// 要素型は u32 に固定してある。任意の型にするには T: Copy と
// 初期値の与え方（const 文脈で作れる値）を決める必要がある。
#![no_std]

use core::cell::Cell;

pub struct CriticalSection(());

#[inline]
pub fn with_critical_section<R>(f: impl FnOnce(&CriticalSection) -> R) -> R {
    let cs = CriticalSection(());
    f(&cs)
}

/// 容量 N のリングバッファ。1要素を空けて満杯と空を区別する。
/// 実際に保持できるのは N-1 個。
pub struct Queue<const N: usize> {
    buf: [Cell<u32>; N],
    head: Cell<usize>, // 次に読む位置
    tail: Cell<usize>, // 次に書く位置
}

// 証拠なしには触れないが、with_critical_section が割り込みを止めるまでは根拠を欠く（27.2）。
unsafe impl<const N: usize> Sync for Queue<N> {}

impl<const N: usize> Queue<N> {
    pub const fn new() -> Self {
        // N = 0 では buf が空で添字が必ず範囲外になるので、Queue<0> はビルドで拒む（付録F）。
        const { assert!(N > 0) };
        Self {
            buf: [const { Cell::new(0) }; N],
            head: Cell::new(0),
            tail: Cell::new(0),
        }
    }

    #[inline]
    fn next(i: usize) -> usize {
        if i + 1 == N { 0 } else { i + 1 }
    }

    /// 書き込む。満杯なら false を返す。
    pub fn push(&self, _cs: &CriticalSection, v: u32) -> bool {
        let t = self.tail.get();
        let n = Self::next(t);
        if n == self.head.get() {
            return false; // 満杯
        }
        // 添字が範囲内であることは next() の不変条件から分かるが、
        // コンパイラには伝わらないので境界検査が残る（付録F 参照）。
        self.buf[t].set(v);
        self.tail.set(n);
        true
    }

    /// 読み出す。空なら None を返す。
    pub fn pop(&self, _cs: &CriticalSection) -> Option<u32> {
        let h = self.head.get();
        if h == self.tail.get() {
            return None; // 空
        }
        let v = self.buf[h].get();
        self.head.set(Self::next(h));
        Some(v)
    }
}

static Q: Queue<8> = Queue::new();

#[unsafe(no_mangle)]
pub fn produce(v: u32) -> bool {
    with_critical_section(|cs| Q.push(cs, v))
}

#[unsafe(no_mangle)]
pub fn consume() -> u32 {
    with_critical_section(|cs| Q.pop(cs)).unwrap_or(0)
}
