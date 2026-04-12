use core::marker::PhantomData;

#[repr(transparent)]
pub struct Volatile<T>(T);

impl<T> Volatile<T> {
    #[inline]
    pub fn write(&mut self, value: T) {
        unsafe { core::ptr::write_volatile(&raw mut self.0, value) }
    }
}

impl<T: Copy> Volatile<T> {
    #[inline]
    pub fn read(&self) -> T {
        unsafe { core::ptr::read_volatile(&raw const self.0) }
    }
}

#[repr(C)]
struct Pio {
    per: Volatile<u32>,      // 0x00 PIO Enable Register
    pdr: Volatile<u32>,      // 0x04 PIO Disable Register
    psr: Volatile<u32>,      // 0x08 PIO Status Register
    _res0: u32,              // 0x0C
    oer: Volatile<u32>,      // 0x10 Output Enable Register
    odr: Volatile<u32>,      // 0x14 Output Disable Register
    osr: Volatile<u32>,      // 0x18 Output Status Register
    _res1: u32,              // 0x1C
    ifer: Volatile<u32>,     // 0x20 Input Filter Enable Register
    ifdr: Volatile<u32>,     // 0x24 Input Filter Disable Register
    ifsr: Volatile<u32>,     // 0x28 Input Filter Status Register
    _res2: u32,              // 0x2C
    sodr: Volatile<u32>,     // 0x30 Set Output Data Register
    codr: Volatile<u32>,     // 0x34 Clear Output Data Register
    odsr: Volatile<u32>,     // 0x38 Output Data Status Register
    pdsr: Volatile<u32>,     // 0x3C Pin Data Status Register
    ier: Volatile<u32>,      // 0x40 Interrupt Enable Register
    idr: Volatile<u32>,      // 0x44 Interrupt Disable Register
    imr: Volatile<u32>,      // 0x48 Interrupt Mask Register
    isr: Volatile<u32>,      // 0x4C Interrupt Status Register
    mder: Volatile<u32>,     // 0x50 Multi-driver Enable Register
    mddr: Volatile<u32>,     // 0x54 Multi-driver Disable Register
    mdsr: Volatile<u32>,     // 0x58 Multi-driver Status Register
    _res3: u32,              // 0x5C
    pudr: Volatile<u32>,     // 0x60 Pull-up Disable Register
    puer: Volatile<u32>,     // 0x64 Pull-up Enable Register
    pusr: Volatile<u32>,     // 0x68 Pull-up Status Register
    _res4: u32,              // 0x6C
    abcdsr1: Volatile<u32>,  // 0x70 Peripheral ABCD Select Register 1
    abcdsr2: Volatile<u32>,  // 0x74 Peripheral ABCD Select Register 2
    _res5: [u32; 2],         // 0x78-0x7C
    ifscdr: Volatile<u32>,   // 0x80 Input Filter Slow Clock Disable Register
    ifscer: Volatile<u32>,   // 0x84 Input Filter Slow Clock Enable Register
    ifscsr: Volatile<u32>,   // 0x88 Input Filter Slow Clock Status Register
    scdr: Volatile<u32>,     // 0x8C Slow Clock Divider Debouncing Register
    ppddr: Volatile<u32>,    // 0x90 Pad Pull-down Disable Register
    ppder: Volatile<u32>,    // 0x94 Pad Pull-down Enable Register
    ppdsr: Volatile<u32>,    // 0x98 Pad Pull-down Status Register
    _res6: u32,              // 0x9C
    ower: Volatile<u32>,     // 0xA0 Output Write Enable Register
    owdr: Volatile<u32>,     // 0xA4 Output Write Disable Register
    owsr: Volatile<u32>,     // 0xA8 Output Write Status Register
    _res7: u32,              // 0xAC
    aimer: Volatile<u32>,    // 0xB0 Additional Interrupt Modes Enable Register
    aimdr: Volatile<u32>,    // 0xB4 Additional Interrupt Modes Disable Register
    aimmr: Volatile<u32>,    // 0xB8 Additional Interrupt Modes Mask Register
    _res8: u32,              // 0xBC
    esr: Volatile<u32>,      // 0xC0 Edge Select Register
    lsr: Volatile<u32>,      // 0xC4 Level Select Register
    elsr: Volatile<u32>,     // 0xC8 Edge/Level Status Register
    _res9: u32,              // 0xCC
    fellsr: Volatile<u32>,   // 0xD0 Falling Edge / Low Level Select Register
    rehlsr: Volatile<u32>,   // 0xD4 Rising Edge / High Level Select Register
    frlhsr: Volatile<u32>,   // 0xD8 Fall/Rise - Low/High Status Register
    _res10: u32,             // 0xDC Reserved
    locksr: Volatile<u32>,   // 0xE0 Lock Status Register
    wpmr: Volatile<u32>,     // 0xE4 Write Protection Mode Register
    wpsr: Volatile<u32>,     // 0xE8 Write Protection Status Register
    _res11: [u32; 5],        // 0xEC-0xFC Reserved
    schmitt: Volatile<u32>,  // 0x100 Schmitt Trigger Register
    _res12: [u32; 3],        // 0x104-0x10C Reserved
    _res13: u32,             // 0x110 Reserved
    _res14: [u32; 3],        // 0x114-0x11C Reserved
    _res15: [u32; 12],       // 0x120-0x14C Reserved
    pcmr: Volatile<u32>,     // 0x150 Parallel Capture Mode Register
    pcier: Volatile<u32>,    // 0x154 Parallel Capture Interrupt Enable Register
    pcidr: Volatile<u32>,    // 0x158 Parallel Capture Interrupt Disable Register
    pcimr: Volatile<u32>,    // 0x15C Parallel Capture Interrupt Mask Register
    pcisr: Volatile<u32>,    // 0x160 Parallel Capture Interrupt Status Register
    pcrhr: Volatile<u32>,    // 0x164 Parallel Capture Reception Holding Register
    _res16: [u32; 10],       // 0x168-0x18C Reserved for PDC registers
}

pub struct Pioa;
pub struct Piob;
pub struct Pioc;

pub struct Input;
pub struct Output;
pub struct PeripheralA;
pub struct PeripheralB;

pub trait PortId {
    const BASE: u32;
}

impl PortId for Pioa { const BASE: u32 = 0x400E_0E00; }
impl PortId for Piob { const BASE: u32 = 0x400E_1000; }
impl PortId for Pioc { const BASE: u32 = 0x400E_1200; }

pub struct Port<PORT: PortId> {
    _port: PhantomData<PORT>,
}

impl<PORT: PortId> Copy for Port<PORT> {}
impl<PORT: PortId> Clone for Port<PORT> {
    fn clone(&self) -> Self { *self }
}

impl<PORT: PortId> Port<PORT> {
    #[must_use]
    pub const fn new() -> Self {
        Self { _port: PhantomData }
    }

    #[must_use]
    pub const fn pin<const N: u8>(self) -> Pin<PORT, Input, N> {
        Pin { _port: PhantomData, _mode: PhantomData }
    }

    #[inline]
    fn regs() -> &'static mut Pio {
        unsafe { &mut *(PORT::BASE as *mut Pio) }
    }
}

impl<PORT: PortId> Default for Port<PORT> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Ports {
    pub a: Port<Pioa>,
    pub b: Port<Piob>,
    pub c: Port<Pioc>,
}

impl Ports {
    #[must_use]
    pub const fn new() -> Self {
        Self { a: Port::new(), b: Port::new(), c: Port::new() }
    }
}

impl Default for Ports {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Pin<PORT: PortId, MODE, const N: u8> {
    _port: PhantomData<PORT>,
    _mode: PhantomData<MODE>,
}

impl<PORT: PortId, MODE, const N: u8> Pin<PORT, MODE, N> {
    #[inline]
    const fn mask() -> u32 {
        1u32 << N
    }

    #[inline]
    fn regs() -> &'static mut Pio {
        Port::<PORT>::regs()
    }

    #[inline]
    #[must_use]
    pub fn is_high(&self) -> bool {
        (Self::regs().pdsr.read() & Self::mask()) != 0
    }

    #[inline]
    #[must_use]
    pub fn into_peripheral_a(self) -> Pin<PORT, PeripheralA, N> {
        let r = Self::regs();
        let m = Self::mask();
        r.pdr.write(m);
        let s1 = r.abcdsr1.read() & !m;
        let s2 = r.abcdsr2.read() & !m;
        r.abcdsr1.write(s1);
        r.abcdsr2.write(s2);
        Pin { _port: PhantomData, _mode: PhantomData }
    }

    #[inline]
    #[must_use]
    pub fn into_peripheral_b(self) -> Pin<PORT, PeripheralB, N> {
        let r = Self::regs();
        let m = Self::mask();
        r.pdr.write(m);
        let s1 = r.abcdsr1.read() | m;
        let s2 = r.abcdsr2.read() & !m;
        r.abcdsr1.write(s1);
        r.abcdsr2.write(s2);
        Pin { _port: PhantomData, _mode: PhantomData }
    }
}

impl<PORT: PortId, const N: u8> Pin<PORT, Input, N> {
    #[inline]
    #[must_use]
    pub fn into_output(self) -> Pin<PORT, Output, N> {
        let r = Self::regs();
        let m = Self::mask();
        r.per.write(m); // hand pin to PIO controller
        r.oer.write(m); // output enable
        Pin { _port: PhantomData, _mode: PhantomData }
    }

    #[inline]
    #[must_use]
    pub fn into_input_pullup(self) -> Self {
        let r = Self::regs();
        let m = Self::mask();
        r.per.write(m);
        r.odr.write(m);
        r.puer.write(m);
        self
    }
}

impl<PORT: PortId, const N: u8> Pin<PORT, Output, N> {
    #[inline]
    pub fn set_high(&mut self) {
        Self::regs().sodr.write(Self::mask());
    }

    #[inline]
    pub fn set_low(&mut self) {
        Self::regs().codr.write(Self::mask());
    }
}

// Example usage from main after PMC clock enable for PIOB/PIOC:
//
// let ports = Ports::new();
// let mut led = ports.c.pin::<23>().into_output();
// let _tx = ports.b.pin::<2>().into_peripheral_a();
// let _rx = ports.b.pin::<3>().into_peripheral_a();
// led.set_low();
// led.set_high();