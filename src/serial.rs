use core::marker::PhantomData;

use crate::gpio::Volatile;

#[allow(dead_code)]
#[repr(C)]
struct Uart {
    cr: Volatile<u32>,       // 0x00 Control Register
    mr: Volatile<u32>,       // 0x04 Mode Register
    ier: Volatile<u32>,      // 0x08 Interrupt Enable Register
    idr: Volatile<u32>,      // 0x0C Interrupt Disable Register
    imr: Volatile<u32>,      // 0x10 Interrupt Mask Register
    isr: Volatile<u32>,      // 0x14 Interrupt Status Register
    rhr: Volatile<u32>,      // 0x18 Receiver Holding Register (read-only)
    thr: Volatile<u32>,      // 0x1C Transmitter Holding Register (write-only)
    brgr: Volatile<u32>,     // 0x20 Baud Rate Generator Register
    _res0: [u32; 55],        // 0x0024-0x00FF reserved (55 words to reach 0x0100)
    _res1: [u32; 10],        // 0x0100-0x0127 PDC area (reserved)
}

#[allow(dead_code)]
const UART0_BASE: u32 = 0x400E_0600;
#[allow(dead_code)]
const UART1_BASE: u32 = 0x400E_0800;

pub struct Uart0;
pub struct Uart1;

pub trait UartId { const BASE: u32; }

impl UartId for Uart0 { const BASE: u32 = UART0_BASE; }
impl UartId for Uart1 { const BASE: u32 = UART1_BASE; }

pub struct SerialPort<UART: UartId> {
    _uart: PhantomData<UART>,
}

impl<UART: UartId> SerialPort<UART> {
    #[must_use]
    pub const fn new() -> Self {
        Self { _uart: PhantomData }
    }

    #[inline]
    fn regs() -> &'static mut Uart {
        unsafe { &mut *(UART::BASE as *mut Uart) }
    }

    #[must_use]
    #[inline]
    pub fn tx_ready(&self) -> bool {
        const UART_SR_TXRDY: u32 = 1 << 1;
        (Self::regs().isr.read() & UART_SR_TXRDY) != 0
    }

    #[inline]
    pub fn write_byte(&mut self, byte: u8) {
        while !self.tx_ready() {}
        Self::regs().thr.write(u32::from(byte));
    }

    #[inline]
    pub fn write_str(&mut self, message: &str) {
        for byte in message.bytes() {
            self.write_byte(byte);
        }
    }

    #[inline]
    pub fn init_8n1(&mut self, mck_hz: u32, baud_hz: u32) {
        const UART_CR_RSTRX: u32 = 1 << 2;
        const UART_CR_RSTTX: u32 = 1 << 3;
        const UART_CR_RXEN: u32 = 1 << 4;
        const UART_CR_TXEN: u32 = 1 << 6;
        const UART_MR_CHMODE_NORMAL: u32 = 0 << 14;
        const UART_MR_PAR_NO: u32 = 4 << 9;

        let regs = Self::regs();
        regs.cr.write(UART_CR_RSTRX | UART_CR_RSTTX);
        regs.mr.write(UART_MR_CHMODE_NORMAL | UART_MR_PAR_NO);
        regs.brgr.write(mck_hz / (16 * baud_hz));
        regs.cr.write(UART_CR_TXEN | UART_CR_RXEN);
    }
}

impl<UART: UartId> Default for SerialPort<UART> {
    fn default() -> Self {
        Self::new()
    }
}
