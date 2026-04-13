use core::marker::PhantomData;
use crate::gpio::Volatile;
use crate::pmc::{Pmc, PmcController};

#[repr(C)]
pub struct RtcRegisters {
    cr: Volatile<u32>,       // 0x00 Control Register
    mr: Volatile<u32>,       // 0x04 Mode Register
    timr: Volatile<u32>,     // 0x08 Time Register (read-only)
    calr: Volatile<u32>,     // 0x0C Calendar Register (read-only)
    timalr: Volatile<u32>,   // 0x10 Time Alarm Register (read-only)
    calalar: Volatile<u32>,  // 0x14 Calendar Alarm Register (read-only)
    sr: Volatile<u32>,       // 0x18 Status Register (read-only)
    sccr: Volatile<u32>,     // 0x1C Status Clear Command Register (write-only)
    ier: Volatile<u32>,      // 0x20 Interrupt Enable Register (write-only)
    idr: Volatile<u32>,      // 0x24 Interrupt Disable Register (write-only)
    imr: Volatile<u32>,      // 0x28 Interrupt Mask Register (read-only)
    ver: Volatile<u32>,      // 0x2C Valid Entry Register (read-only)
    _res0: [u32; 53],        // 0x30-0xFC reserved (53 words to reach 0x100)
}

const RTC_BASE: u32 = 0x400E_1460;

#[inline]
#[must_use]
pub fn rtc_regs() -> &'static mut RtcRegisters {
    unsafe { &mut *(RTC_BASE as *mut RtcRegisters) }
}

pub struct RtcController {
    _regs: PhantomData<RtcRegisters>,
}

impl Default for RtcController {
    fn default() -> Self {
        Self::new()
    }
}

impl RtcController {
    #[must_use]
    pub const fn new() -> Self {
        Self { _regs: PhantomData }
    }

    pub fn init(&mut self, pmc_controller: &PmcController::<Pmc>) {
        // Enable the RTC peripheral clock (PID 17).
        pmc_controller.peripheral_clock_enable(17);
    }
}