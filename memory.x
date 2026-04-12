MEMORY
{
    FLASH (rx)  : ORIGIN = 0x00400000, LENGTH = 2048K   
    SRAM  (rwx) : ORIGIN = 0x20000000, LENGTH = 160K    
}

SECTIONS
{
    .vector_table ORIGIN(FLASH) :
    {
        KEEP(*(.vector_table))   /* our VECTOR_TABLE array */
    } > FLASH

    .text :
    {
        *(.text .text.*);
        *(.rodata .rodata.*);
    } > FLASH

    .data : AT (ADDR(.text) + SIZEOF(.text))
    {
        _sdata = .;
        *(.data .data.*);
        _edata = .;
    } > SRAM
    _sidata = LOADADDR(.data);   /* address in Flash where initial .data is stored */

    .bss :
    {
        _sbss = .;
        *(.bss .bss.* COMMON);
        _ebss = .;
    } > SRAM
}