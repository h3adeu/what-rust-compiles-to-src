// 起動処理を自分で書く。std がやっていたことを手で並べる。
#![no_std]
#![no_main]

use core::panic::PanicInfo;
use core::ptr::{addr_of, addr_of_mut, write_volatile};

// リンカスクリプトが定義するシンボル。値ではなくアドレスに意味がある。
unsafe extern "C" {
    static mut _data_start: u8;
    static mut _data_end: u8;
    static _data_load: u8;
    static mut _bss_start: u8;
    static mut _bss_end: u8;
    static _stack_top: u8;
}

// 初期値のある静的変数。フラッシュから RAM へ写す対象になる。
static mut COUNTER: u32 = 0x1234_5678;

// 初期値ゼロの静的変数。bss に置かれる。
static mut BUFFER: [u32; 16] = [0; 16];

// naked にするのは、スタックポインタを設定する前にコンパイラが入口の命令（rsp を使うもの）を置かないようにするため
#[unsafe(no_mangle)]
#[unsafe(naked)]
#[unsafe(link_section = ".text._start")]
pub unsafe extern "C" fn _start() -> ! {
    core::arch::naked_asm!(
        // 1. スタックポインタを設定する
        "mov rsp, offset {top}",
        // 2・3 と main は Rust の関数に任せる。call が戻りアドレスを積むので ABI の整列が保たれる
        "call {init}",
        // init は戻らないが、戻ってきたら不正命令で止める
        "ud2",
        top = sym _stack_top,
        init = sym init,
    );
}

unsafe extern "C" fn init() -> ! {
    unsafe {
        // 2. .data をフラッシュから RAM へ写す
        let src = addr_of!(_data_load);
        let dst = addr_of_mut!(_data_start);
        let len = addr_of!(_data_end) as usize - dst as usize;
        core::ptr::copy_nonoverlapping(src, dst, len);

        // 3. .bss を 0 で埋める
        let bss = addr_of_mut!(_bss_start);
        let bss_len = addr_of!(_bss_end) as usize - bss as usize;
        core::ptr::write_bytes(bss, 0, bss_len);
    }

    main()
}

fn main() -> ! {
    unsafe {
        // volatile にしないと、誰も読まない書き込みとして最適化で消される
        write_volatile(addr_of_mut!(COUNTER), 0x1234_5678);
        write_volatile(addr_of_mut!(BUFFER) as *mut u32, 42);
    }
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
