#![no_std]
#![no_main]

use crate::gpio::{Ports, Volatile};
use crate::serial::{SerialPort, Uart1};
use crate::pmc::*;

pub mod gpio;
pub mod serial;
pub mod pmc;

unsafe extern "C" {
    static mut _sdata: u32;
    static mut _edata: u32;
    static mut _sidata: u32; // start of .data load image in Flash

    static mut _sbss: u32;
    static mut _ebss: u32;
}

#[repr(C)]
struct Pmc {
    scer: Volatile<u32>,
    scdr: Volatile<u32>,
    scsr: Volatile<u32>,
    _res0: u32,
    pcer0: Volatile<u32>, // 0x10 Peripheral Clock Enable 0
    // rest not needed yet
}

const PMC_BASE: u32 = 0x400E_0400;      // from product mapping
#[allow(dead_code)]
const PID_PIOA: u32 = 11;               // Peripheral ID for PIOA (SAM4S datasheet Table 11-1)
const PID_PIOB: u32 = 12;               // Peripheral ID for PIOB
const PID_PIOC: u32 = 13;               // Peripheral ID for PIOC
#[allow(dead_code)]
const PID_UART0: u32 = 8;               // Peripheral ID for UART0
const PID_UART1: u32 = 9;               // Peripheral ID for UART1

fn pmc() -> &'static mut Pmc {
    unsafe { &mut *(PMC_BASE as *mut Pmc) }
}

const LED0_PIN: u8 = 23;

// PMC Clock Generator Main Oscillator Register (offset 0x20 from PMC base).
// MOSCRCF bits [6:4]: 0b000 = 4 MHz | 0b001 = 8 MHz | 0b010 = 12 MHz.
// Reading this at startup avoids hardcoding an MCK assumption that varies by device.
const PMC_CKGR_MOR_ADDR: u32 = PMC_BASE + 0x20;

// WDT_MR: bit 15 WDDIS disables the watchdog. Write-once per reset cycle.
// Base: 0x400E_1450, MR at offset 0x04.
const WDT_MR: u32 = 0x400E_1454;
const WDT_MR_WDDIS: u32 = 1 << 15;

#[allow(clippy::similar_names)]
extern "C" fn main() -> ! {
    // Disable the watchdog first — it is enabled by default with ~16 s timeout.
    // Without this it resets the MCU periodically, causing irregular TX gaps.
    unsafe { core::ptr::write_volatile(WDT_MR as *mut u32, WDT_MR_WDDIS); }

    let pmc = pmc();
    pmc.pcer0.write(1 << PID_PIOC);    // enable PIOC clock (PID 13)
    pmc.pcer0.write(1 << PID_PIOB);    // enable PIOB clock (PID 12) — required before writing PIO mux regs
    pmc.pcer0.write(1 << PID_UART1);   // enable UART1 clock (PID 9)

    let ports = Ports::new();
    let mut led = ports.c.pin::<LED0_PIN>().into_output();

    
    // give PB2(TX)/PB3(RX) to peripheral A (UART1)
    let _uart1_tx = ports.b.pin::<2>().into_peripheral_a();
    let _uart1_rx = ports.b.pin::<3>().into_peripheral_a();

    // Detect the actual on-chip RC frequency from CKGR_MOR so CD is correct
    // regardless of which RC trim (4/8/12 MHz) the device shipped with.
    let mor = unsafe { core::ptr::read_volatile(PMC_CKGR_MOR_ADDR as *const u32) };
    let moscrcf = (mor >> 4) & 0x7;
    let mck_hz: u32 = match moscrcf {
        0 => 4_000_000,
        1 => 8_000_000,
        _ => 12_000_000,
    };

    let mut uart = SerialPort::<Uart1>::new();
    uart.init_8n1(mck_hz, 9_600);

    loop {
        uart.write_byte(b'A');

        led.set_high();
        delay(mck_hz, 2);
        led.set_low();
        delay(mck_hz, 2);
    }
}

fn delay(mck_hz: u32, seconds: u32) {
    // mck_hz --> cycles per second, so 1 cycle is 1/mck_hz seconds.
    let cycle_s = 1.0 / (mck_hz as f32);
    // So now. 1 cycle = cycle_s seconds, so 1 second = 1/cycle_s cycles.
    // is this not the same as mck_hz? Yes, but this way we can easily compute the total cycles for any number of seconds.
    let cycles_per_second = 1.0 / cycle_s;
    // So for N seconds, we need N * cycles_per_second cycles.
    let total_counts = (seconds as f32 * cycles_per_second) as u32;
    
    for _ in 0..total_counts {
        unsafe { core::arch::asm!("nop") }
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {
        unsafe { core::arch::asm!("bkpt") }
    }
}


extern "C" fn reset_handler() -> ! {
    unsafe {
        // Copy .data from Flash (_sidata) to SRAM (_sdata.._edata)
        let mut src = &raw const _sidata;
        // Destination start address of .data in SRAM
        let mut dst = (&raw const _sdata).cast_mut();

        // copy word by word until we reach the end of .data
        while dst < (&raw const _edata).cast_mut() {
            *dst = *src;
            dst = dst.add(1);
            src = src.add(1);
        }

        // Zero .bss (_sbss.._ebss)
        let mut bss = (&raw const _sbss).cast_mut();
        while bss < (&raw const _ebss).cast_mut() {
            // zero initialize .bss
            *bss = 0;
            bss = bss.add(1);
        }

        // Call your Rust main function
        main();
    }
}

#[repr(C)]
pub union VectorEntry {
    value: u32,
    func: unsafe extern "C" fn() -> !,
}

#[unsafe(link_section = ".vector_table")]
#[unsafe(no_mangle)]
pub static VECTOR_TABLE: [VectorEntry; 2] = [
    VectorEntry { value: 0x2002_8000 },           // initial MSP (top of SRAM) [web:10][web:41]
    VectorEntry { func: reset_handler },          // reset handler
];
