extern crate alloc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use spin::Mutex;

#[derive(Clone)]
pub struct FileEntry {
    pub name: String,
    pub dir: String,
    pub content: String,
    pub is_dir: bool,
}

pub struct VirtualFileSystem {
    pub files: Vec<FileEntry>,
}

impl VirtualFileSystem {
    pub fn new() -> Self {
        let mut fs = Self { files: Vec::new() };
        fs.create_dir("/", "System");
        fs.create_dir("/", "Users");
        fs.create_dir("/Users", "Koala");
        fs.create_dir("/Users/Koala", "Desktop");
        fs.create_dir("/Users/Koala", "Documents");
        fs.write_file(
            "/Users/Koala/Documents",
            "bemvindo.txt",
            "Bem-vindo ao KoalOS Ultimate 2.0! Sistema 100% ARM64 Bare-Metal.",
        );
        fs.write_file(
            "/System",
            "kernel.cfg",
            "ARCH=AArch64\nCPU=Cortex-A72\nVIDEO=1280x720x32\nHEAP=64MB",
        );
        fs
    }

    pub fn create_dir(&mut self, parent: &str, name: &str) {
        self.files.push(FileEntry {
            name: name.to_string(),
            dir: parent.to_string(),
            content: String::new(),
            is_dir: true,
        });
    }

    pub fn write_file(&mut self, dir: &str, name: &str, content: &str) {
        if let Some(existing) = self
            .files
            .iter_mut()
            .find(|f| f.dir == dir && f.name == name && !f.is_dir)
        {
            existing.content = content.to_string();
        } else {
            self.files.push(FileEntry {
                name: name.to_string(),
                dir: dir.to_string(),
                content: content.to_string(),
                is_dir: false,
            });
        }
    }

    pub fn list_dir(&self, dir: &str) -> Vec<FileEntry> {
        self.files
            .iter()
            .filter(|f| f.dir == dir)
            .cloned()
            .collect()
    }
}

pub static VFS: Mutex<Option<VirtualFileSystem>> = Mutex::new(None);

pub fn init_fs() {
    *VFS.lock() = Some(VirtualFileSystem::new());
}
