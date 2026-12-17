use core::fmt::{self, Write};
use core::ptr::{read_volatile, write_volatile};

const MMIO_BASE: usize = 0xFE00_0000;
const GPFSEL1: *mut u32 = (MMIO_BASE + 0x0020_0004) as *mut u32;
const GPIO_PUP_PDN_CNTRL_REG0: *mut u32 = (MMIO_BASE + 0x0020_00E4) as *mut u32;
const AUX_ENABLES: *mut u32 = (MMIO_BASE + 0x0021_5004) as *mut u32;
const AUX_MU_IO_REG: *mut u32 = (MMIO_BASE + 0x0021_5040) as *mut u32;
const AUX_MU_IER_REG: *mut u32 = (MMIO_BASE + 0x0021_5044) as *mut u32;
const AUX_MU_IIR_REG: *mut u32 = (MMIO_BASE + 0x0021_5048) as *mut u32;
const AUX_MU_LCR_REG: *mut u32 = (MMIO_BASE + 0x0021_504C) as *mut u32;
const AUX_MU_MCR_REG: *mut u32 = (MMIO_BASE + 0x0021_5050) as *mut u32;
const AUX_MU_LSR_REG: *mut u32 = (MMIO_BASE + 0x0021_5054) as *mut u32;
const AUX_MU_CNTL_REG: *mut u32 = (MMIO_BASE + 0x0021_5060) as *mut u32;
const AUX_MU_BAUD_REG: *mut u32 = (MMIO_BASE + 0x0021_5068) as *mut u32;

pub struct MiniUart;

impl MiniUart {
    pub fn init() {
        unsafe {
            write_volatile(AUX_ENABLES, read_volatile(AUX_ENABLES) | 1);
            write_volatile(AUX_MU_CNTL_REG, 0);
            write_volatile(AUX_MU_LCR_REG, 3);
            write_volatile(AUX_MU_MCR_REG, 0);
            write_volatile(AUX_MU_IER_REG, 0);
            write_volatile(AUX_MU_IIR_REG, 0xC6);
            write_volatile(AUX_MU_BAUD_REG, 541);

            let mut sel1 = read_volatile(GPFSEL1);
            sel1 &= !((7 << 12) | (7 << 15));
            sel1 |= (2 << 12) | (2 << 15);
            write_volatile(GPFSEL1, sel1);

            let mut pup = read_volatile(GPIO_PUP_PDN_CNTRL_REG0);
            pup &= !((3 << 28) | (3 << 30));
            write_volatile(GPIO_PUP_PDN_CNTRL_REG0, pup);

            write_volatile(AUX_MU_CNTL_REG, 3);
        }
    }

    pub fn write_byte(&self, byte: u8) {
        unsafe {
            while (read_volatile(AUX_MU_LSR_REG) & 0x20) == 0 {
                core::hint::spin_loop();
            }
            write_volatile(AUX_MU_IO_REG, byte as u32);
        }
    }

    pub fn read_byte_nonblocking(&self) -> Option<u8> {
        unsafe {
            if (read_volatile(AUX_MU_LSR_REG) & 0x01) != 0 {
                Some((read_volatile(AUX_MU_IO_REG) & 0xFF) as u8)
            } else {
                None
            }
        }
    }
}

impl Write for MiniUart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.write_byte(b'\r');
            }
            self.write_byte(byte);
        }
        Ok(())
    }
}
