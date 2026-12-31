/* 生成コードを読む kernel.elf 用の配置（起動時の番地はブートローダが決める）。
   1 MiB 未満は古い約束で予約されているため使わない。 */
ENTRY(_start)

SECTIONS
{
    . = 1M;

    .text : { *(.text._start) *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.*) }
    .bss : {
        *(.bss .bss.*)
        . = ALIGN(16);
        _stack_bottom = .;
        . += 16K;
        _stack_top = .;
    }

    /DISCARD/ : { *(.eh_frame) *(.comment) }
}
