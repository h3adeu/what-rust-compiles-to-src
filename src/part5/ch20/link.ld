/* マイコンを模したメモリ配置。フラッシュと RAM を分ける。 */
MEMORY
{
    FLASH (rx)  : ORIGIN = 0x00100000, LENGTH = 256K
    RAM   (rwx) : ORIGIN = 0x00200000, LENGTH = 64K
}

/* スタックは RAM の末尾から下に向かって伸びる */
_stack_top = ORIGIN(RAM) + LENGTH(RAM);

ENTRY(_start)

SECTIONS
{
    /* 命令と読み出し専用データはフラッシュに置く */
    .text : {
        KEEP(*(.text._start))
        *(.text .text.*)
    } > FLASH

    .rodata : {
        *(.rodata .rodata.*)
    } > FLASH

    /* 初期値のあるデータは、実体をフラッシュに、実行時の場所を RAM に置く */
    .data : {
        _data_start = .;
        *(.data .data.*)
        _data_end = .;
    } > RAM AT > FLASH
    _data_load = LOADADDR(.data);

    /* 初期値ゼロのデータは RAM だけ */
    .bss (NOLOAD) : {
        _bss_start = .;
        *(.bss .bss.*)
        *(COMMON)
        _bss_end = .;
    } > RAM

    /* ヒープは bss の後ろから、スタックの手前まで */
    _heap_start = .;
    _heap_end = _stack_top - 4K;

    /DISCARD/ : { *(.eh_frame) *(.comment) }
}
