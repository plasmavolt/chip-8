use crate::font::Font;
use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug)]
pub struct Cpu {
    memory: [u8; 4096],
    display: [bool; 64 * 32],
    pc: usize,
    idx: u16,
    stk: Vec<u16>,
    delay: u8,
    sound: u8,
    v: [u8; 16],
}

pub enum CpuError {
    Io(io::Error),
    Rom(String),
}

enum Opcode {
    ClearScreen,
    Jump { addr: u16 },
    SetRegister { vx: u8, value: u8 },
    AddToRegister { vx: u8, value: u8 },
    SetIndex { addr: u16 },
    Draw { vx: u8, vy: u8, n: u8 },
}

impl From<io::Error> for CpuError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl Cpu {
    pub fn new(font: &Font) -> Self {
        let mut memory = [0; 4096];
        let glyphs = font.glyphs();
        for i in 0usize..16 {
            for j in 0usize..5 {
                memory[0x50 + i * 5 + j] = glyphs[i][j];
            }
        }

        Cpu {
            memory,
            display: [false; 64 * 32],
            pc: 0x200,
            idx: 0,
            stk: Vec::new(),
            delay: 0,
            sound: 0,
            v: [0; 16],
        }
    }

    pub fn load_rom(&mut self, filepath: &Path) -> Result<(), CpuError> {
        let rom = fs::read(filepath)?;
        if rom.len() > (4096 - 0x200) {
            return Err(CpuError::Rom(
                "ROM is larger than maximum allowed value (3584 bytes)".into(),
            ));
        }
        self.memory[0x200..0x200 + rom.len()].copy_from_slice(&rom);
        Ok(())
    }

    pub fn step(&mut self) {
        let opcode = self.fetch();
        self.execute(opcode);
    }

    fn fetch(&mut self) -> Opcode {
        todo!();
    }

    fn execute(&mut self, opcode: Opcode) {
        todo!();
    }
}
