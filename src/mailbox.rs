use core::ptr::{read_volatile, write_volatile};

const MMIO_BASE: usize = 0xFE00_0000;
const MBOX_READ: *const u32 = (MMIO_BASE + 0x0000_B880) as *const u32;
const MBOX_STATUS: *const u32 = (MMIO_BASE + 0x0000_B898) as *const u32;
const MBOX_WRITE: *mut u32 = (MMIO_BASE + 0x0000_B8A0) as *mut u32;

const MBOX_FULL: u32 = 0x8000_0000;
const MBOX_EMPTY: u32 = 0x4000_0000;
pub const MBOX_CH_PROP: u8 = 8;

#[repr(C, align(16))]
pub struct MboxBuffer {
    pub data: [u32; 36],
}

pub fn mbox_call(buffer: &mut MboxBuffer, channel: u8) -> bool {
    let addr = (buffer.data.as_ptr() as usize) & !0xF;
    let r = (addr as u32) | ((channel & 0xF) as u32);

    unsafe {
        while (read_volatile(MBOX_STATUS) & MBOX_FULL) != 0 {
            core::hint::spin_loop();
        }
        write_volatile(MBOX_WRITE, r);

        loop {
            while (read_volatile(MBOX_STATUS) & MBOX_EMPTY) != 0 {
                core::hint::spin_loop();
            }
            if read_volatile(MBOX_READ) == r {
                return buffer.data[1] == 0x8000_0000;
            }
        }
    }
}

pub fn get_arm_temperature() -> u32 {
    let mut mbox = MboxBuffer { data: [0; 36] };
    mbox.data[0] = 8 * 4;
    mbox.data[1] = 0;
    mbox.data[2] = 0x0003_0006;
    mbox.data[3] = 8;
    mbox.data[4] = 4;
    mbox.data[5] = 0;
    mbox.data[6] = 0;
    mbox.data[7] = 0;
    if mbox_call(&mut mbox, MBOX_CH_PROP) {
        mbox.data[6] / 1000
    } else {
        45
    }
}
