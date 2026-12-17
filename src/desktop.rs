extern crate alloc;
use crate::allocator::{free_memory_kb, used_memory_kb};
use crate::fb::Framebuffer;
use crate::fs::VFS;
use crate::mailbox::get_arm_temperature;
use crate::timer::uptime_secs;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub struct Desktop {
    pub cursor_x: u32,
    pub cursor_y: u32,
    pub start_menu_open: bool,
    pub terminal_history: Vec<String>,
    pub current_input: String,
    pub current_dir: String,
}

impl Desktop {
    pub fn new() -> Self {
        let mut history = Vec::new();
        history.push("KoalOS Ultimate 2.0 [ARM64 Bare-Metal]".to_string());
        history.push("Escreve 'help' para ver os comandos disponiveis.".to_string());
        Self {
            cursor_x: 640,
            cursor_y: 360,
            start_menu_open: false,
            terminal_history: history,
            current_input: String::new(),
            current_dir: "/Users/Koala".to_string(),
        }
    }

    pub fn execute_command(&mut self, cmd: &str) {
        let trimmed = cmd.trim();
        self.terminal_history
            .push(format!("koala@koalos:{}$ {}", self.current_dir, trimmed));

        match trimmed {
            "help" => {
                self.terminal_history
                    .push("Comandos: help, ls, mem, temp, clear, menu, ver".to_string());
            }
            "clear" => {
                self.terminal_history.clear();
            }
            "ver" => {
                self.terminal_history
                    .push("KoalOS Ultimate v2.0.0 (BCM2711 Cortex-A72)".to_string());
            }
            "mem" => {
                self.terminal_history.push(format!(
                    "RAM Heap: {} KB usados / {} KB livres",
                    used_memory_kb(),
                    free_memory_kb()
                ));
            }
            "temp" => {
                self.terminal_history
                    .push(format!("Temperatura CPU SoC: {} C", get_arm_temperature()));
            }
            "menu" => {
                self.start_menu_open = !self.start_menu_open;
            }
            "ls" => {
                if let Some(ref fs) = *VFS.lock() {
                    let items = fs.list_dir(&self.current_dir);
                    if items.is_empty() {
                        self.terminal_history.push("(diretorio vazio)".to_string());
                    } else {
                        for item in items {
                            let tag = if item.is_dir { "[DIR]" } else { "[ARQ]" };
                            self.terminal_history.push(format!("{} {}", tag, item.name));
                        }
                    }
                }
            }
            "" => {}
            _ => {
                self.terminal_history
                    .push(format!("Comando desconhecido: '{}'", trimmed));
            }
        }

        while self.terminal_history.len() > 14 {
            self.terminal_history.remove(0);
        }
    }

    pub fn draw_window(&self, fb: &mut Framebuffer, x: u32, y: u32, w: u32, h: u32, title: &str) {
        fb.fill_rect(x + 6, y + 6, w, h, 0x0007_0B14);
        fb.fill_rect(x, y, w, h, 0x0018_1E2E);
        fb.draw_rect_outline(x, y, w, h, 0x003B_486B);
        fb.fill_rect(x + 1, y + 1, w - 2, 32, 0x0024_2D45);

        fb.fill_rect(x + w - 90, y + 8, 22, 18, 0x003B_486B);
        fb.draw_text(x + w - 83, y + 10, "_", 0x00FF_FFFF, 2);
        fb.fill_rect(x + w - 62, y + 8, 22, 18, 0x003B_486B);
        fb.draw_text(x + w - 55, y + 10, "[]", 0x00FF_FFFF, 1);
        fb.fill_rect(x + w - 34, y + 8, 24, 18, 0x00E8_1123);
        fb.draw_text(x + w - 26, y + 10, "X", 0x00FF_FFFF, 2);

        fb.draw_text(x + 14, y + 9, title, 0x00FF_FFFF, 2);
    }

    pub fn draw_cursor(&self, fb: &mut Framebuffer) {
        let x = self.cursor_x;
        let y = self.cursor_y;
        for i in 0..16 {
            fb.fill_rect(x, y + i, (i / 2) + 2, 1, 0x00FF_FFFF);
        }
    }

    pub fn render(&self, fb: &mut Framebuffer) {
        fb.draw_wallpaper();

        let desktop_icons = [
            (30, 30, "Este PC", 0x0038_BDF8),
            (30, 120, "Ficheiros", 0x00FB_BF24),
            (30, 210, "Terminal", 0x0034_D399),
            (30, 300, "Definicoes", 0x00A7_8BFA),
        ];
        for (ix, iy, label, color) in desktop_icons {
            fb.fill_rect(ix + 16, iy, 44, 44, color);
            fb.draw_rect_outline(ix + 16, iy, 44, 44, 0x00FF_FFFF);
            fb.draw_text(ix, iy + 52, label, 0x00FF_FFFF, 1);
        }

        self.draw_window(fb, 140, 40, 480, 280, "Explorador de Ficheiros - C:\\Users\\Koala");
        fb.draw_text(158, 86, "Pastas do Sistema:", 0x0060_A5FA, 2);
        fb.draw_text(158, 118, "> [DIR] Desktop", 0x00FB_BF24, 2);
        fb.draw_text(158, 146, "> [DIR] Documents", 0x00FB_BF24, 2);
        fb.draw_text(158, 174, "> [DIR] System", 0x00FB_BF24, 2);
        fb.draw_text(158, 210, "Ficheiros Recentes:", 0x0060_A5FA, 2);
        fb.draw_text(158, 240, "  bemvindo.txt (68 bytes)", 0x00E2_E8F0, 2);
        fb.draw_text(158, 268, "  kernel.cfg   (54 bytes)", 0x00E2_E8F0, 2);

        self.draw_window(fb, 650, 40, 590, 280, "Gestor de Tarefas - Desempenho");
        let temp = get_arm_temperature();
        let used_kb = used_memory_kb();
        fb.draw_text(670, 86, "CPU: Broadcom BCM2711 (4 Cores)", 0x0034_D399, 2);
        fb.draw_text(670, 118, &format!("Temperatura SoC: {} C", temp), 0x00FB_923C, 2);
        fb.draw_text(
            670,
            150,
            &format!("Memoria Heap: {} KB / 65536 KB", used_kb),
            0x0038_BDF8,
            2,
        );
        fb.fill_rect(670, 182, 400, 22, 0x000F_172A);
        let bar_w = ((used_kb * 400) / 65536).max(16) as u32;
        fb.fill_rect(670, 182, bar_w, 22, 0x0038_BDF8);
        fb.draw_text(670, 225, "GPU: VideoCore VI (1280x720 32bpp)", 0x00E2_E8F0, 2);
        fb.draw_text(670, 255, "Modo: Ring 0 / EL1 Bare-Metal", 0x00A7_8BFA, 2);

        self.draw_window(fb, 140, 345, 1100, 310, "KoalOS PowerShell (UART + Teclado)");
        let mut line_y = 388;
        for line in &self.terminal_history {
            fb.draw_text(156, line_y, line, 0x00E2_E8F0, 2);
            line_y += 18;
        }
        let prompt_line = format!("koala@koalos:{}$ {}_", self.current_dir, self.current_input);
        fb.draw_text(156, 628, &prompt_line, 0x0034_D399, 2);

        let tb_y = fb.height - 48;
        fb.fill_rect(0, tb_y, fb.width, 48, 0x000F_172A);
        fb.draw_rect_outline(0, tb_y, fb.width, 1, 0x0033_4155);

        let start_x = (fb.width / 2) - 180;
        fb.fill_rect(start_x, tb_y + 6, 110, 36, 0x0025_63EB);
        fb.draw_text(start_x + 14, tb_y + 16, "Iniciar", 0x00FF_FFFF, 2);

        fb.fill_rect(start_x + 125, tb_y + 8, 32, 32, 0x00FB_BF24);
        fb.fill_rect(start_x + 170, tb_y + 8, 32, 32, 0x0010_B981);
        fb.fill_rect(start_x + 215, tb_y + 8, 32, 32, 0x008B_5CF6);

        let secs = uptime_secs();
        let mins = secs / 60;
        let rem = secs % 60;
        let clock = format!("PT | {:02}:{:02}", mins, rem);
        fb.draw_text(fb.width - 190, tb_y + 16, &clock, 0x00FF_FFFF, 2);

        if self.start_menu_open {
            let mx = (fb.width / 2) - 220;
            let my = tb_y - 310;
            fb.fill_rect(mx, my, 440, 300, 0x001E_293B);
            fb.draw_rect_outline(mx, my, 440, 300, 0x0060_A5FA);
            fb.draw_text(mx + 20, my + 20, "KoalOS Ultimate - Menu Iniciar", 0x0060_A5FA, 2);
            fb.draw_text(mx + 20, my + 65, "* Explorador de Ficheiros", 0x00FF_FFFF, 2);
            fb.draw_text(mx + 20, my + 100, "* KoalOS PowerShell", 0x00FF_FFFF, 2);
            fb.draw_text(mx + 20, my + 135, "* Gestor de Tarefas", 0x00FF_FFFF, 2);
            fb.draw_text(mx + 20, my + 170, "* Definicoes do Sistema", 0x00FF_FFFF, 2);
            fb.draw_text(mx + 20, my + 250, "Utilizador: Koala (Admin)", 0x0094_A3B8, 2);
        }

        self.draw_cursor(fb);
        fb.present();
    }
}
