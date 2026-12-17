use core::ptr::{read_volatile, write_volatile};

const MMIO_BASE: usize = 0xFE00_0000;
const SYSTMR_CLO: *const u32 = (MMIO_BASE + 0x0000_3004) as *const u32;
const SYSTMR_CHI: *const u32 = (MMIO_BASE + 0x0000_3008) as *const u32;

const GPFSEL4: *mut u32 = (MMIO_BASE + 0x0020_0010) as *mut u32;
const GPSET1: *mut u32 = (MMIO_BASE + 0x0020_0020) as *mut u32;
const GPCLR1: *mut u32 = (MMIO_BASE + 0x0020_002C) as *mut u32;

pub fn uptime_us() -> u64 {
    unsafe {
        let mut hi = read_volatile(SYSTMR_CHI);
        let mut lo = read_volatile(SYSTMR_CLO);
        if hi != read_volatile(SYSTMR_CHI) {
            hi = read_volatile(SYSTMR_CHI);
            lo = read_volatile(SYSTMR_CLO);
        }
        ((hi as u64) << 32) | (lo as u64)
    }
}

pub fn uptime_secs() -> u64 {
    uptime_us() / 1_000_000
}

pub fn sleep_ms(ms: u64) {
    let target = uptime_us() + (ms * 1000);
    while uptime_us() < target {
        core::hint::spin_loop();
    }
}

pub fn init_act_led() {
    unsafe {
        let mut val = read_volatile(GPFSEL4);
        val &= !(7 << 6);
        val |= 1 << 6;
        write_volatile(GPFSEL4, val);
    }
}

pub fn set_act_led(on: bool) {
    unsafe {
        if on {
            write_volatile(GPSET1, 1 << (42 - 32));
        } else {
            write_volatile(GPCLR1, 1 << (42 - 32));
        }
    }
}
