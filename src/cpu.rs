use crate::HEIGHT;
use crate::WIDTH;
use crate::font::Font;
use std::fs;
use std::path::Path;
use thiserror::Error;

#[derive(Debug)]
pub struct Cpu {
    memory: [u8; 4096],
    display: [[u8; HEIGHT as usize]; WIDTH as usize],
    pc: usize,
    idx: u16,
    stk: Vec<u16>,
    delay: u8,
    sound: u8,
    v: [u8; 16],
}

#[derive(Debug, Error)]
pub enum CpuError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("ROM error: {0}")]
    Rom(String),
    #[error("Invalid opcode: {0:#06x}")]
    Opcode(u16),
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
            display: [[0; HEIGHT as usize]; WIDTH as usize],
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

    pub fn draw(&self, frame: &mut [u8]) {
        for y in 0..HEIGHT as usize {
            for x in 0..WIDTH as usize {
                let on = self.display[x][y] != 0;
                let pixel = if on {
                    [0xDC, 0xD7, 0xBA, 0xFF]
                } else {
                    [0x1D, 0x1C, 0x19, 0xFF]
                };
                let idx = (y * WIDTH as usize + x) * 4;
                frame[idx..idx + 4].copy_from_slice(&pixel);
            }
        }
    }

    pub fn step(&mut self) -> Result<(), CpuError> {
        let opcode = self.fetch();
        self.execute(opcode)?;
        Ok(())
    }

    fn fetch(&mut self) -> u16 {
        // read two consecutive bytes from memory and combine into one 16-bit opcode
        let opcode: u16 = (self.memory[self.pc] as u16) << 8 | (self.memory[self.pc + 1] as u16);
        self.pc += 2;
        opcode
    }

    fn execute(&mut self, opcode: u16) -> Result<(), CpuError> {
        let cat = opcode >> 12; // cat is short for category. just using slang
        let x = (opcode >> 8 & 0xF) as u8; // second nibble
        let y = (opcode >> 4 & 0xF) as u8; // third nibble
        let n = (opcode & 0xF) as u8; // fourth nibble
        let nn = opcode & 0xFF; // second byte
        let nnn = opcode & 0xFFF; // second, third, fourth nibbles
        match cat {
            0x0 => match nnn {
                0x0E0 => self.display = [[0; HEIGHT as usize]; WIDTH as usize], // clear
                0x0EE => self.pc = self.stk.pop().unwrap() as usize,            // ret
                _ => return Err(CpuError::Opcode(opcode)),
            },
            0x1 => self.pc = nnn as usize, // jump
            0x2 => {
                self.stk.push(self.pc as u16);
                self.pc = nnn as usize;
            } // call subroutine
            0x3 => todo!(),                // skip if VX == NN
            0x4 => todo!(),                // skip if VX != NN
            0x5 => todo!(),                // skip if VX == VY
            0x6 => self.v[x as usize] = nn as u8, // set VX = NN
            0x7 => self.v[x as usize] += nn as u8, // add NN to VX
            0x8 => todo!(),                // arithmetic/logic
            0x9 => todo!(),                // skip if VX != VY
            0xA => self.idx = nnn,
            0xB => todo!(),
            0xC => todo!(),
            0xD => {
                let (vx, vy) = (
                    self.v[x as usize] % WIDTH as u8,
                    self.v[y as usize] % HEIGHT as u8,
                );
                for i in 0..n {
                    let row: u8 = self.memory[(self.idx + i as u16) as usize];
                    for j in 0..8 {
                        if vx + j >= WIDTH as u8 {
                            break;
                        }
                        self.display[(vx + j) as usize][(vy + i) as usize] ^= (row >> (7 - j)) & 1;
                    }
                }
            }
            0xE => todo!(),
            0xF => todo!(),
            _ => return Err(CpuError::Opcode(opcode)),
        }
        Ok(())
    }
}
