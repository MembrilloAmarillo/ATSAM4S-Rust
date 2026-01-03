#![no_std]
#![no_main]

use core::panic::PanicInfo;

const SYSTEM_CLOCK_HZ : u32 = 12_000_000;

/* Linker script symbols */
unsafe extern "C" {
    static mut _sbss: u32;
    static mut _ebss: u32;
    static mut _sdata: u32;
    static mut _edata: u32;
    static _etext: u32;
    static _estack: u32;
}

/* Wrapper pointer type that is Sync so it can live in a static */
#[repr(transparent)]
pub struct SyncPtr(*const ());
unsafe impl Sync for SyncPtr {}

/* Default exception/interrupt handler */
#[unsafe(no_mangle)]
pub extern "C" fn DefaultHandler() {
    loop {}
}

/* HardFault handler */
#[unsafe(no_mangle)]
pub extern "C" fn HardFault() -> ! {
    loop {}
}

/* Reset handler */
#[unsafe(no_mangle)]
pub unsafe extern "C" fn Reset() -> ! {
  // Copy initialized data
  let mut dest = (&raw mut _sdata) as *mut u32;
  let mut src  = (&raw const _etext) as *const u32;
  let end_data = (&raw const _edata) as *const _ as usize;

  while (dest as usize) < (end_data) {
      core::ptr::write_volatile(dest, core::ptr::read_volatile(src));
      dest = dest.add(1);
      src  = src.add(1);
  }

  // Zero BSS
  let mut bss = (&raw mut _sbss) as *mut u32;
  let end_bss = (&raw const _ebss) as *const _ as usize;

  while (bss as usize) < (end_bss) {
      core::ptr::write_volatile(bss, 0);
      bss = bss.add(1);
  }

  main()
}

fn systick_delay_ms(ms: u32) {
    const SYST_CSR: *mut u32 = 0xE000E010 as *mut u32;
    const SYST_RVR: *mut u32 = 0xE000E014 as *mut u32;
    const SYST_CVR: *mut u32 = 0xE000E018 as *mut u32;

    unsafe {
        // reload for ms
        core::ptr::write_volatile(SYST_RVR, ms * (SYSTEM_CLOCK_HZ / 1000));
        // clear current
        core::ptr::write_volatile(SYST_CVR, 0);
        // enable with processor clock
        core::ptr::write_volatile(SYST_CSR, 1 << 0 | 1 << 2);

        // wait until count flag
        while (core::ptr::read_volatile(SYST_CSR) & 1 << 16) == 0 {}
    }
}


/// Safety: writing raw pointers to control registers
fn clock_init() {
    use core::ptr::{read_volatile, write_volatile};

    // Base addresses for PMC registers
    const PMC_BASE: u32 = 0x400E0400;
    const CKGR_MOR: *mut u32 = (PMC_BASE + 0x20) as *mut u32;
    const CKGR_PLLAR: *mut u32 = (PMC_BASE + 0x28) as *mut u32;
    const PMC_MCKR: *mut u32 = (PMC_BASE + 0x30) as *mut u32;
    const PMC_SR: *const u32 = (PMC_BASE + 0x68) as *const u32;

    unsafe {
        // 1) Enable main oscillator (use internal or external as needed).
        // Example: internal RC; this may be already enabled.
        // Wait for MAINRDY in PMC_SR if using external crystal.

        // 2) Setup PLLA for desired frequency
        // Format: CKGR_PLLAR = (1 << 29) | (DIVA << 0) | (MULA << 16)
        // DIVA = input divider, MULA = multiplier
        // For 12MHz external: DIVA = 1, MULA = (PLLout/12MHz - 1)
        // Here example is conceptual:
        write_volatile(
            CKGR_PLLAR,
            (1 << 29) |         // Must set bit 29 = 1 for PLLA
            (1 << 0)  |         // DIVA = 1
            (9 << 16),          // MULA = 9 -> multiplies by (9 + 1) = 10
        );

        // 3) Wait for PLL lock (LOCKA)
        while (read_volatile(PMC_SR) & (1 << 1)) == 0 {}

        // 4) Switch Master Clock to PLLA
        let mut mck = read_volatile(PMC_MCKR);
        mck &= !0x3;          // Clear CSS field
        mck |= 0x2;           // CSS = PLLA Clock
        write_volatile(PMC_MCKR, mck);

        // Wait for MCKRDY
        while (read_volatile(PMC_SR) & (1 << 3)) == 0 {}
    }
}

#[allow(non_snake_case)]
fn gpio_blink() -> ! {
    use core::ptr::{read_volatile, write_volatile};

    // Base address for PIOC registers
    const PIOC_BASE: u32 = 0x400E1200;

    // Offsets for PIOC registers
    const PIO_PER: *mut u32  = (PIOC_BASE + 0x00) as *mut u32;
    const PIO_OER: *mut u32  = (PIOC_BASE + 0x10) as *mut u32;
    const PIO_SODR: *mut u32 = (PIOC_BASE + 0x30) as *mut u32;
    const PIO_CODR: *mut u32 = (PIOC_BASE + 0x34) as *mut u32;

    // PMC Peripheral Enable Register for PIOC
    const PMC_PCER0: *mut u32 = 0x400E0410 as *mut u32;
    // PIOC ID is 13 for SAM4S; you check datasheet if needed
    const ID_PIOC: u32 = 13;

    unsafe {
        // Turn on PIOC clock
        write_volatile(PMC_PCER0, 1 << ID_PIOC);

        // Configure PC23 as general purpose I/O
        write_volatile(PIO_PER, 1 << 23);

        // Set PC23 as output
        write_volatile(PIO_OER, 1 << 23);

        loop {
          // Turn LED on (active low)
          write_volatile(PIO_CODR, 1 << 23);

          // Simple busy-wait delay
          systick_delay_ms(1000);

          // Turn LED off
          write_volatile(PIO_SODR, 1 << 23);

          systick_delay_ms(1000);
        }
    }
}

fn disable_watchdog() {
    unsafe {
        const WDT_MR: *mut u32 = 0x400E1454 as *mut u32;  // Watchdog Mode Register
        // Set WDDIS (bit 15) to disable the watchdog
        core::ptr::write_volatile(WDT_MR, 1 << 15);
    }
}


/* Your main */
#[unsafe(no_mangle)]
pub extern "C" fn main() -> ! {
  clock_init();
  disable_watchdog();
  gpio_blink();
  loop {}
}

/* Cortex‑M vector table */
#[unsafe(link_section = ".vector_table")]
#[unsafe(no_mangle)]
pub static VECTOR_TABLE: [SyncPtr; 16] = [
    SyncPtr(unsafe { (&raw const _estack) as *const _ as *const () }),
    SyncPtr(Reset as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(HardFault as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
    SyncPtr(DefaultHandler as *const ()),
];

/* Panic handler */
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
