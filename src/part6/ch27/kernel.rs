// 第27章の総合演習: 協調的なタスク実行環境。
//
// 仕様
//   - 固定個数のタスクを周期起動する
//   - タスクは短時間で戻る（プリエンプションはしない）
//   - 時間はタイマ割り込みが進めるティックで数える
//   - ヒープを使わず、すべて静的に確保する
//   - タスクは共有状態に排他区間の中でアクセスする
#![no_std]
#![no_main]

use core::cell::Cell;
use core::panic::PanicInfo;
use core::ptr::write_volatile;
use core::sync::atomic::{AtomicU32, Ordering};

// ---- 時間 ---------------------------------------------------------------

/// 起動からのティック数。タイマ割り込みが進める。
static TICKS: AtomicU32 = AtomicU32::new(0);

/// タイマ割り込みから呼ぶ。実機ではベクタテーブルに載せる。
#[unsafe(no_mangle)]
pub extern "C" fn timer_tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

#[inline]
fn now() -> u32 {
    TICKS.load(Ordering::Relaxed)
}

// ---- 排他区間 -----------------------------------------------------------

/// 割り込みを止めているあいだだけ作れる証拠。
/// 共有状態へのアクセスに、この値の参照を要求する。
pub struct CriticalSection(());

/// 割り込みを禁止して f を実行する。
/// 実機では PRIMASK（Cortex-M）や、cli と IF の復元（x86）で操作する。
#[inline]
pub fn with_critical_section<R>(f: impl FnOnce(&CriticalSection) -> R) -> R {
    // ここで割り込みを禁止する
    let cs = CriticalSection(());
    let r = f(&cs);
    // ここで元に戻す
    r
}

/// 排他区間の中でだけ触れる値。
pub struct Shared<T> {
    value: Cell<T>,
}

// 排他区間の証拠がなければ触れないので、共有してよい。
unsafe impl<T: Send> Sync for Shared<T> {}

impl<T: Copy> Shared<T> {
    pub const fn new(v: T) -> Self {
        Self { value: Cell::new(v) }
    }

    #[inline]
    pub fn get(&self, _cs: &CriticalSection) -> T {
        self.value.get()
    }

    #[inline]
    pub fn set(&self, _cs: &CriticalSection, v: T) {
        self.value.set(v);
    }
}

// ---- タスク -------------------------------------------------------------

/// タスク本体。周期ごとに1回呼ばれる。
type TaskFn = fn(u32);

pub struct Task {
    body: TaskFn,
    period: u32,
    next_run: Cell<u32>,
}

impl Task {
    pub const fn new(body: TaskFn, period: u32) -> Self {
        Self {
            body,
            period,
            next_run: Cell::new(0),
        }
    }
}

// タスク表は静的に確保する。個数はコンパイル時に決まる。
const NUM_TASKS: usize = 3;

pub struct Scheduler {
    tasks: [Task; NUM_TASKS],
}

// 単一の実行文脈からしか触らない前提。
unsafe impl Sync for Scheduler {}

impl Scheduler {
    /// 期限の来たタスクを1周ぶん実行する。
    fn run_once(&self, t: u32) {
        for task in &self.tasks {
            if t.wrapping_sub(task.next_run.get()) < u32::MAX / 2 {
                (task.body)(t);
                task.next_run.set(t.wrapping_add(task.period));
            }
        }
    }
}

// ---- 出力 ---------------------------------------------------------------

const MMIO_LED: *mut u32 = 0x4000_0000 as *mut u32;
const MMIO_LOG: *mut u32 = 0x4000_0004 as *mut u32;

#[inline]
fn led(state: u32) {
    unsafe { write_volatile(MMIO_LED, state) };
}

#[inline]
fn log(value: u32) {
    unsafe { write_volatile(MMIO_LOG, value) };
}

// ---- 共有状態とタスク ---------------------------------------------------

static COUNTER: Shared<u32> = Shared::new(0);

fn task_blink(t: u32) {
    led(t & 1);
}

fn task_count(_t: u32) {
    with_critical_section(|cs| {
        let v = COUNTER.get(cs).wrapping_add(1);
        COUNTER.set(cs, v);
    });
}

fn task_report(_t: u32) {
    let v = with_critical_section(|cs| COUNTER.get(cs));
    log(v);
}

static SCHED: Scheduler = Scheduler {
    tasks: [
        Task::new(task_blink, 1),
        Task::new(task_count, 2),
        Task::new(task_report, 10),
    ],
};

// ---- エントリポイント ---------------------------------------------------

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    loop {
        let t = now();
        SCHED.run_once(t);
        // 実機ではここで WFI（割り込み待ち）に入る
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    led(0xffff_ffff);
    loop {}
}

// ---- ベクタテーブル -----------------------------------------------------
// 実機ではハードウェアがこの表からハンドラのアドレスを読む。
// #[used] を付けないと、誰も参照しないので最適化で消える。
type Handler = extern "C" fn();

#[used]
#[unsafe(no_mangle)]
#[unsafe(link_section = ".vectors")]
pub static VECTORS: [Handler; 2] = [default_handler, timer_tick];

extern "C" fn default_handler() {
    loop {}
}
