// no_std では使えないものを並べた例。コンパイルは通らない。
#![no_std]

pub fn uses_vec() -> Vec<u32> {
    vec![1, 2, 3]
}

pub fn uses_string() -> String {
    String::from("hello")
}

pub fn uses_println() {
    println!("hello");
}
