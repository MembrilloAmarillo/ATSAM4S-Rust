use core::marker::PhantomData;
use core::ops::{Div, Mul};

use crate::gpio::Volatile;

// Power Managment Controller. Power consumption optimization system.
// It can enable or disable clock inputs to many of the peripherals and the Cortex-M4 processor.
// The Supply Controller selects between the 32 kHz RC oscillator or the slow crystal oscillator.
// The one not selected is disabled automatically for power optimization.
//
// By default the chip runs out of the master clock using the fast RC oscillator running at 4 MHz
// The user can trim the 8 and 12 MHz RC oscillator frequencies by software.
//

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hertz(pub u32);

impl Hertz {
    pub const fn hz(v: u32)  -> Self { Self(v) }
    pub const fn khz(v: u32) -> Self { Self(v * 1_000) }
    pub const fn mhz(v: u32) -> Self { Self(v * 1_000_000) }
    pub const fn raw(self)   -> u32  { self.0 }
}

impl Div<u32> for Hertz { type Output = Self; fn div(self, r: u32) -> Self { Self(self.0 / r) } }
impl Mul<u32> for Hertz { type Output = Self; fn mul(self, r: u32) -> Self { Self(self.0 * r) } }

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum fast_rc_oscillator {
    MHz_4,
    MHz_8,
    MHz_12
}

pub enum MasterClockSourceType {
    Slow,
    Main,
    Plla,
    Pllb
}

pub enum ClockPrescaler {
    DefaultClock,
    DividedBy2,
    DividedBy4,
    DividedBy8,
    DividedBy16,
    DividedBy32,
    DividedBy64,
    DividedBy3,
}

#[repr(C)]
pub struct PmcRegs {
    scer : Volatile<u32>, // System Clock Enable Register
    cder : Volatile<u32>, // System Clock Disable Register 
    scsr : Volatile<u32>,
    _res0 : Volatile<u32>, 
    pcer0 : Volatile<u32>,
    pcdr0 : Volatile<u32>,
    pcsr0 : Volatile<u32>,
    _res1 : Volatile<u32>,
    mor   : Volatile<u32>,
    mcfr  : Volatile<u32>,
    pllar : Volatile<u32>,
    pllb  : Volatile<u32>,
    mckr  : Volatile<u32>,
    _res2 : Volatile<u32>,
    usb   : Volatile<u32>,
    _res3 : Volatile<u32>,
    pck0  : Volatile<u32>,
    pck1  : Volatile<u32>,
    pck2  : Volatile<u32>,
    _res4 : [u32 ; 4],
    ier   : Volatile<u32>,
    idr   : Volatile<u32>,
    sr    : Volatile<u32>,
    imr   : Volatile<u32>,
    fsmr  : Volatile<u32>,
    fspr  : Volatile<u32>,
    focr  : Volatile<u32>,
    _res5 : [u32; 25],
    wpmr  : Volatile<u32>,
    wpsr  : Volatile<u32>,
    _res6 : [u32; 4],
    pcer1 : Volatile<u32>,
    pcdr1 : Volatile<u32>,
    pcsr1 : Volatile<u32>,
    _res7 : Volatile<u32>,
    ocr   : Volatile<u32>,
    _res8 : [u32; 12],
}

const PMC_BASE: u32 = 0x400E_0400;

pub trait PmcId { const BASE: u32; }
pub struct Pmc;
impl PmcId for Pmc { const BASE : u32 = PMC_BASE; }

pub struct PmcController<Pmc: PmcId> {
    freq : Hertz,
    _pmc : PhantomData<Pmc>
}

impl<Pmc: PmcId> PmcController<Pmc> {
    pub const fn new() -> Self {
        Self { freq: Hertz::mhz(4), _pmc : PhantomData } 
    }
    
    pub fn get_regs() -> &'static mut PmcRegs {
        unsafe { &mut *(Pmc::BASE as *mut PmcRegs) }   
    } 

    pub fn get_freq(&self) -> Hertz {
        self.freq
    }

    pub fn enable_usb_device_port(&self) {
        let pmc_reg = Self::get_regs();
        pmc_reg.scer.write(1 << 7);
        if self.write_protection_violation_status() {
            // @todo: do something
        }
    }

    pub fn enable_pkc(&self, pck_id : u8 ) {
        let pmc_reg = Self::get_regs();
        pmc_reg.scer.write(1 << 7);
        match pck_id {
            0 => pmc_reg.scer.write(1 << 8), 
            1 => pmc_reg.scer.write(1 << 9), 
            2 => pmc_reg.scer.write(1 << 10), 
            3_u8..=u8::MAX => todo!()
        }
        if self.write_protection_violation_status() {
            // @todo: do something
        }
    }

    pub fn disable_usb_device_port(&self) {
        let pmc_reg = Self::get_regs();
        pmc_reg.cder.write(1 << 7);
        if self.write_protection_violation_status() {
            // @todo: do something
        }
    }

    pub fn disable_pkc(&self, pck_id : u8 ) {
        let pmc_reg = Self::get_regs();
        match pck_id {
            0 => pmc_reg.cder.write(1 << 8), 
            1 => pmc_reg.cder.write(1 << 9), 
            2 => pmc_reg.cder.write(1 << 10), 
            3_u8..=u8::MAX => todo!()
        }
        if self.write_protection_violation_status() {
            // @todo: do something
        }
    }

    pub fn is_usb_device_port_enabled(&self) -> bool {
        let mask : u32 = 0x01;
        let pmc_reg = Self::get_regs();

        if pmc_reg.scsr.read() >> 7 & mask == mask {
            true
        } else {
            false
        }
    }

    pub fn is_pck_enabled(&self, pck_id : u8) -> bool {
        let mask : u32 = 0x01;
        let pmc_reg = Self::get_regs();

        if pck_id > 2 {
            todo!();  
            //return false;
        } 

        if pmc_reg.scsr.read() >> (8 + pck_id as u32)  & mask == mask {
            true
        } else {
            false
        }
    }

    // true if there has been a violation
    pub fn write_protection_violation_status(&self) -> bool {
        let pmc_reg = Self::get_regs();
        let wpvs = 0x01;
        if pmc_reg.wpsr.read() & wpvs == wpvs {
            true 
        } else {
            false
        }
    }

    pub fn peripheral_clock_enable(&self, pid: u32) {
        if pid < 8 || pid > 31 {
            todo!();
        }
        
        let pmc_reg = Self::get_regs();
        pmc_reg.pcer0.write(1 << pid);
    }

    pub fn peripheral_clock_disable(&self, pid: u32) {
        if pid < 8 || pid > 31 {
            todo!();
        }
        
        let pmc_reg = Self::get_regs();
        pmc_reg.pcdr0.write(1 << pid);
    }

    // true if enabled
    pub fn peripheral_clock_status(&self, pid: u32) -> bool {
        if pid < 8 || pid > 31 {
            todo!();
        }

        let mask: u32 = 1 << pid;
        
        let pmc_reg = Self::get_regs();
        if pmc_reg.pcsr0.read() & mask == mask {
            true 
        } else {
            false
        }
    }

    pub fn clear_write_protection(&self) {
        let wpkey : u32 = 0x504D4300;

        let pmc_reg = Self::get_regs();
        pmc_reg.wpmr.write(wpkey);
    }

    pub fn enable_write_protection(&self) {
        let wpkey : u32 = 0x504D4301;

        let pmc_reg = Self::get_regs();
        pmc_reg.wpmr.write(wpkey);
    }

    // When MOSCXTEN is set, the MOSCXTS flag is set once the main crystal oscillator start-up time is achieved.
    // note: MOSCXTBY must be cleared
    // note: A crystal must be connected between XIN and XOUT
    pub fn enable_main_crystal_oscillator(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        pmc_reg.mor.write(lifted | 1);
    }

    // An external clock must be connected on XIN.
    // When MOSCXTBY is set, the MOSCXTS flag in PMC_SR is automatically set.
    // Clearing MOSCXTEN and MOSCXTBY bits resets the MOSCXTS flag.
    // note: When the main crystal oscillator bypass is disabled (MOSCXTBY = 0), 
    // the MOSCXTS flag must be read at 0 in PMC_SR before enabling the main crystal oscillator (MOSCXTEN = 1). 
    pub fn main_crystal_oscillator_bypass(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        pmc_reg.mor.write((1 << 1) | lifted);
    }

    pub fn set_device_on_wait_mode(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        pmc_reg.mor.write((1 << 2) | lifted);
    }

    pub fn main_on_chip_rc_oscillator_enable(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        pmc_reg.mor.write((1 << 3) | lifted);
    }

    pub fn main_on_chip_rc_oscillator_disable(&self) {
        let pmc_reg = Self::get_regs();
        pmc_reg.mor.write(0 << 3);
    }

    pub fn set_main_on_chip_rc_oscillator_frequency(&self, selection: fast_rc_oscillator) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        match selection {
            fast_rc_oscillator::MHz_4  => pmc_reg.mor.write(lifted | 1 << 4), 
            fast_rc_oscillator::MHz_8  => pmc_reg.mor.write(lifted | 1 << 5),
            fast_rc_oscillator::MHz_12 => pmc_reg.mor.write(lifted | 1 << 6),
        }
    }

    pub fn set_oscillator_start_up_time(&self, time: u8) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        pmc_reg.mor.write(lifted | ((time as u32) << 8));
    }

    // 0 if main on-chip RC oscillator
    // 1 if main crystal oscillator
    pub fn select_main_oscillator(&self, oscillator: u8) {
        if oscillator > 1 {
            todo!();
        }
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();

        pmc_reg.mor.write(lifted | ((oscillator as u32) << 24));
    }

    // note: 
    //       1. The slow RC oscillator must be enabled when the CFDEN is enabled.
    //       2. The clock failure detection must be enabled only when system clock MCK selects the fast RC oscillator.
    //       3. Then the status register must be read 2 slow clock cycles after enabling.
    pub fn enable_clock_failure_detector(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mor.read();
        pmc_reg.mor.write(lifted | (1 << 25));
    }

    pub fn set_main_clock_freq(&self, freq: u16) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mcfr.read();

        pmc_reg.mor.write(lifted | freq as u32);
    }

    pub fn is_main_clock_freq_measure_ready(&self) -> bool {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mcfr.read();
        let _val = (lifted >> 16) & 0x01 as u32;

        ((pmc_reg.mcfr.read() >> 16) & 0x01) == 1
    }

    pub fn reset_rc_oscillator_freq_measure(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.mcfr.read();
        pmc_reg.mcfr.write(lifted | (1 << 20));
    }

    pub fn enable_plla(&self) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.pllar.read();
        pmc_reg.pllar.write(lifted | (1 << 29));
    }

    // if 0: plla is disabled 
    // if 1: divider is bypassed (divide by 1) PLLA is enabled 
    // 2 - 255 clock is divided by DIVA
    pub fn set_plla_front_end_divider(&self, diva: u8) {
        let pmc_reg = Self::get_regs();
        let lifted = pmc_reg.pllar.read();
        pmc_reg.pllar.write(lifted | diva as u32);
    }

    pub fn set_plla_counter(&self, counter: u8) {
        let pmc_reg = Self::get_regs();
        let mask_of_6b : u8 = 0x3F;
        let count = counter & mask_of_6b;
        let lifted = pmc_reg.pllar.read();
        pmc_reg.pllar.write(lifted | ((count as u32) << 8));
    }

    pub fn set_plla_multiplier(&self, mula: u16) {
        let pmc_reg = Self::get_regs();
        let mask_of_11b : u16 = 0x07FF;
        let count = mula & mask_of_11b;
        let lifted = pmc_reg.pllar.read();
        pmc_reg.pllar.write(lifted | ((count as u32) << 16));
    }

    pub fn set_master_clock_source(&self, source: MasterClockSourceType) {
        let pmc_reg = Self::get_regs();
        let lifted  = pmc_reg.mckr.read(); 
        let source_clock : u8;
        match source {
            MasterClockSourceType::Slow => source_clock = 0,
            MasterClockSourceType::Main => source_clock = 1,
            MasterClockSourceType::Plla => source_clock = 2,
            MasterClockSourceType::Pllb => source_clock = 3,
        }

        pmc_reg.mckr.write(lifted | source_clock as u32);
    }

    pub fn set_clock_prescaler(&self, prescaler: ClockPrescaler) {
        let pmc_reg = Self::get_regs();
        let lifted  = pmc_reg.mckr.read(); 
        let source_prescaler: u8;
        match prescaler {
            ClockPrescaler::DefaultClock => source_prescaler = 0,
            ClockPrescaler::DividedBy2 => source_prescaler = 1,
            ClockPrescaler::DividedBy4 => source_prescaler = 2,
            ClockPrescaler::DividedBy8 => source_prescaler = 3,
            ClockPrescaler::DividedBy16 => source_prescaler = 4,
            ClockPrescaler::DividedBy32 => source_prescaler = 5,
            ClockPrescaler::DividedBy64 => source_prescaler = 6,
            ClockPrescaler::DividedBy3 => source_prescaler = 7,
        }

        pmc_reg.mckr.write(lifted | (source_prescaler as u32) << 4);
    }

    pub fn set_plla_divisor_by_2(&self) {
        let pmc_reg = Self::get_regs();
        let lifted  = pmc_reg.mckr.read(); 
        pmc_reg.mckr.write(lifted | 1 << 12);
    }

    pub fn set_pllb_divisor_by_2(&self) {
        let pmc_reg = Self::get_regs();
        let lifted  = pmc_reg.mckr.read(); 
        pmc_reg.mckr.write(lifted | 1 << 13);
    }
}

















