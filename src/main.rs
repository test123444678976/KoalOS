#![no_std]
#![no_main]

extern crate alloc;

mod allocator;
mod desktop;
mod fb;
mod fs;
mod mailbox;
mod timer;
mod uart;

use core::arch::global_asm;
use core::fmt::Write;
use core::panic::PanicInfo;
use desktop::Desktop;
use fb::Framebuffer;
use timer::{init_act_led, set_act_led, sleep_ms, uptime_us};
use uart::MiniUart;

global_asm!(include_str!("boot.s"));

#[no_mangle]
pub extern "C" fn kmain() -> ! {
    MiniUart::init();
    init_act_led();
    set_act_led(true);

    let mut uart = MiniUart;
    writeln!(uart, "[BOOT] KoalOS Ultimate 2.0 a iniciar...").ok();

    allocator::init_heap();
    fs::init_fs();

    if let Some(mut fb) = Framebuffer::init(1280, 720) {
        let mut de = Desktop::new();
        de.render(&mut fb);

        let mut last_tick = uptime_us();
        let mut led_on = true;

        loop {
            if let Some(byte) = uart.read_byte_nonblocking() {
                if byte == b'\r' || byte == b'\n' {
                    let cmd = de.current_input.clone();
                    de.current_input.clear();
                    de.execute_command(&cmd);
                    de.render(&mut fb);
                } else if byte == 8 || byte == 127 {
                    de.current_input.pop();
                    de.render(&mut fb);
                } else if byte >= 32 && byte <= 126 {
                    de.current_input.push(byte as char);
                    de.render(&mut fb);
                }
            }

            let now = uptime_us();
            if now - last_tick >= 1_000_000 {
                last_tick = now;
                led_on = !led_on;
                set_act_led(led_on);
                de.render(&mut fb);
            }
        }
    } else {
        loop {
            set_act_led(true);
            sleep_ms(120);
            set_act_led(false);
            sleep_ms(120);
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut uart = MiniUart;
    writeln!(uart, "\n[KERNEL PANIC] {}", info).ok();
    loop {
        set_act_led(true);
        sleep_ms(80);
        set_act_led(false);
        sleep_ms(80);
    }
}
