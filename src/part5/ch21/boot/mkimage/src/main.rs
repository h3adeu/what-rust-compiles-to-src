// 引数のカーネル ELF から BIOS 用のディスクイメージを作る
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let kernel = PathBuf::from(args.next().expect("カーネルのパス"));
    let out = PathBuf::from(args.next().unwrap_or_else(|| "bios.img".into()));
    bootloader::BiosBoot::new(&kernel)
        .create_disk_image(&out)
        .expect("ディスクイメージの作成に失敗");
    println!("{}", out.display());
}
