extern crate alloc;
use crate::mailbox::{mbox_call, MboxBuffer, MBOX_CH_PROP};
use alloc::vec;
use alloc::vec::Vec;
use core::ptr::copy_nonoverlapping;

const FONT_8X8: [[u8; 8]; 96] = include!("font8x8.inc");

pub struct Framebuffer {
    pub hw_ptr: *mut u32,
    pub backbuffer: Vec<u32>,
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
}

impl Framebuffer {
    pub fn init(req_width: u32, req_height: u32) -> Option<Self> {
        let mut mbox = MboxBuffer { data: [0; 36] };

        mbox.data[0] = 35 * 4;
        mbox.data[1] = 0;
        mbox.data[2] = 0x0004_8003;
        mbox.data[3] = 8;
        mbox.data[4] = 8;
        mbox.data[5] = req_width;
        mbox.data[6] = req_height;
        mbox.data[7] = 0x0004_8004;
        mbox.data[8] = 8;
        mbox.data[9] = 8;
        mbox.data[10] = req_width;
        mbox.data[11] = req_height;
        mbox.data[12] = 0x0004_8009;
        mbox.data[13] = 8;
        mbox.data[14] = 8;
        mbox.data[15] = 0;
        mbox.data[16] = 0;
        mbox.data[17] = 0x0004_8005;
        mbox.data[18] = 4;
        mbox.data[19] = 4;
        mbox.data[20] = 32;
        mbox.data[21] = 0x0004_8006;
        mbox.data[22] = 4;
        mbox.data[23] = 4;
        mbox.data[24] = 1;
        mbox.data[25] = 0x0004_0001;
        mbox.data[26] = 8;
        mbox.data[27] = 8;
        mbox.data[28] = 4096;
        mbox.data[29] = 0;
        mbox.data[30] = 0x0004_0008;
        mbox.data[31] = 4;
        mbox.data[32] = 4;
        mbox.data[33] = 0;
        mbox.data[34] = 0;

        if mbox_call(&mut mbox, MBOX_CH_PROP) && mbox.data[20] == 32 && mbox.data[28] != 0 {
            let fb_addr = (mbox.data[28] & 0x3FFF_FFFF) as *mut u32;
            let w = mbox.data[5];
            let h = mbox.data[6];
            let pitch = mbox.data[33] / 4;
            let backbuffer = vec![0u32; (pitch * h) as usize];
            Some(Self {
                hw_ptr: fb_addr,
                backbuffer,
                width: w,
                height: h,
                pitch,
            })
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn put_pixel(&mut self, x: u32, y: u32, color: u32) {
        if x < self.width && y < self.height {
            let idx = (y * self.pitch + x) as usize;
            self.backbuffer[idx] = color;
        }
    }

    pub fn fill_rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: u32) {
        for dy in 0..h {
            let py = y + dy;
            if py >= self.height {
                break;
            }
            let row_start = (py * self.pitch) as usize;
            for dx in 0..w {
                let px = x + dx;
                if px >= self.width {
                    break;
                }
                self.backbuffer[row_start + (px as usize)] = color;
            }
        }
    }

    pub fn draw_rect_outline(&mut self, x: u32, y: u32, w: u32, h: u32, color: u32) {
        self.fill_rect(x, y, w, 1, color);
        self.fill_rect(x, y + h - 1, w, 1, color);
        self.fill_rect(x, y, 1, h, color);
        self.fill_rect(x + w - 1, y, 1, h, color);
    }

    pub fn draw_wallpaper(&mut self) {
        for y in 0..self.height {
            let r = 10 + ((y * 18) / self.height);
            let g = 28 + ((y * 65) / self.height);
            let b = 68 + ((y * 120) / self.height);
            let color = (r << 16) | (g << 8) | b;
            let row_start = (y * self.pitch) as usize;
            for x in 0..self.width {
                self.backbuffer[row_start + (x as usize)] = color;
            }
        }
    }

    pub fn draw_char(&mut self, x: u32, y: u32, c: char, fg: u32, scale: u32) {
        let idx = if (c as usize) >= 32 && (c as usize) <= 127 {
            (c as usize) - 32
        } else {
            0
        };
        let glyph = FONT_8X8[idx];
        for row in 0..8 {
            for col in 0..8 {
                if (glyph[row] >> col) & 1 == 1 {
                    self.fill_rect(
                        x + (col as u32) * scale,
                        y + (row as u32) * scale,
                        scale,
                        scale,
                        fg,
                    );
                }
            }
        }
    }

    pub fn draw_text(&mut self, mut x: u32, y: u32, text: &str, fg: u32, scale: u32) {
        for c in text.chars() {
            if c == '\n' {
                continue;
            }
            self.draw_char(x, y, c, fg, scale);
            x += 8 * scale;
        }
    }

    pub fn present(&self) {
        unsafe {
            copy_nonoverlapping(
                self.backbuffer.as_ptr(),
                self.hw_ptr,
                self.backbuffer.len(),
            );
        }
    }
}
