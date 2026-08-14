use crate::HEIGHT;
use crate::WIDTH;
use crate::font::Font;
use rand;
use std::fs;
use std::path::Path;
use thiserror::Error;

pub const CLOCK_SPEED_HZ: u32 = 700;
const INSTRUCTIONS_PER_FRAME: u32 = CLOCK_SPEED_HZ / 60;
const FONT_MEMORY_ADDR: usize = 0x50;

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
    key_pressed: Option<u8>,
    key_released: Option<u8>,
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
                memory[FONT_MEMORY_ADDR + i * 5 + j] = glyphs[i][j];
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
            key_pressed: None,
            key_released: None,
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

    pub fn key_pressed(&mut self, key: u8) {
        self.key_pressed = Some(key);
    }

    // we want to handle key release in diff ways depending on opcode
    pub fn key_released(&mut self) {
        self.key_released = Some(self.key_pressed.take().unwrap()); // handle panic behavior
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

    pub fn tick(&mut self) -> Result<(), CpuError> {
        for _ in 0..INSTRUCTIONS_PER_FRAME {
            let opcode = self.fetch();
            self.execute(opcode)?;
        }

        if self.delay > 0 {
            self.delay -= 1;
        }
        if self.sound > 0 {
            self.sound -= 1;
        }

        if let Some(_) = self.key_released {
            self.key_released = None;
        }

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
            0x3 => {
                if self.v[x as usize] as u16 == nn {
                    self.pc += 2;
                }
            } // skip if VX == NN
            0x4 => {
                if self.v[x as usize] as u16 != nn {
                    self.pc += 2;
                }
            } // skip if VX != NN
            0x5 => {
                if n != 0 {
                    return Err(CpuError::Opcode(opcode));
                }
                if self.v[x as usize] == self.v[y as usize] {
                    self.pc += 2;
                }
            } // skip if VX == VY
            0x6 => self.v[x as usize] = nn as u8, // set VX = NN
            0x7 => self.v[x as usize] = self.v[x as usize].wrapping_add(nn as u8), // add NN to VX
            0x8 => match n {
                0x0 => self.v[x as usize] = self.v[y as usize],
                0x1 => self.v[x as usize] |= self.v[y as usize],
                0x2 => self.v[x as usize] &= self.v[y as usize],
                0x3 => self.v[x as usize] ^= self.v[y as usize],
                0x4 => {
                    let (result, carry) = self.v[x as usize].overflowing_add(self.v[y as usize]);
                    self.v[x as usize] = result;
                    if carry {
                        self.v[0xF] = 1;
                    } else {
                        self.v[0xF] = 0;
                    }
                }
                0x5 => {
                    let (result, carry) = self.v[x as usize].overflowing_sub(self.v[y as usize]);
                    self.v[x as usize] = result;
                    if carry {
                        self.v[0xF] = 0;
                    } else {
                        self.v[0xF] = 1;
                    }
                }
                0x6 => {
                    // todo: make configurable, since behavior changed for chip-48
                    self.v[x as usize] = self.v[y as usize];
                    let bit = self.v[x as usize] & 1;
                    self.v[x as usize] >>= 1;
                    self.v[0xF] = bit;
                }
                0x7 => {
                    let (result, carry) = self.v[y as usize].overflowing_sub(self.v[x as usize]);
                    self.v[x as usize] = result;
                    if carry {
                        self.v[0xF] = 0;
                    } else {
                        self.v[0xF] = 1;
                    }
                }
                0xE => {
                    // todo: make configurable, since behavior changed for chip-48
                    self.v[x as usize] = self.v[y as usize];
                    let bit = self.v[x as usize] >> 7;
                    self.v[x as usize] <<= 1;
                    self.v[0xF] = bit;
                }
                _ => return Err(CpuError::Opcode(opcode)),
            }, // arithmetic/logic
            0x9 => {
                if n != 0 {
                    return Err(CpuError::Opcode(opcode));
                }
                if self.v[x as usize] != self.v[y as usize] {
                    self.pc += 2;
                }
            } // skip if VX != VY
            0xA => self.idx = nnn,
            0xB => self.pc = nnn as usize + self.v[0] as usize, // todo: jump with offset configurability
            0xC => self.v[x as usize] = rand::random::<u8>() & nn as u8,
            0xD => {
                let (vx, vy) = (
                    self.v[x as usize] % WIDTH as u8,
                    self.v[y as usize] % HEIGHT as u8,
                );
                self.v[0xF] = 0;
                for i in 0..n {
                    if vy + i >= HEIGHT as u8 {
                        break;
                    }
                    let row: u8 = self.memory[(self.idx + i as u16) as usize];
                    for j in 0..8 {
                        if vx + j >= WIDTH as u8 {
                            break;
                        }
                        let bit = (row >> (7 - j)) & 1;
                        let pxl = &mut self.display[(vx + j) as usize][(vy + i) as usize];
                        if *pxl & bit == 1 {
                            self.v[0xF] = 1;
                        }
                        *pxl ^= bit;
                    }
                }
            }
            0xE => match nn {
                0x9E => {
                    if self.key_pressed == Some(self.v[x as usize]) {
                        self.pc += 2;
                    }
                }
                0xA1 => {
                    if self.key_pressed != Some(self.v[x as usize]) {
                        self.pc += 2;
                    }
                }
                _ => return Err(CpuError::Opcode(opcode)),
            },
            0xF => match nn {
                0x65 => {
                    for i in 0..=x as usize {
                        self.v[i] = self.memory[self.idx as usize + i];
                    }
                }
                0x55 => {
                    for i in 0..=x as usize {
                        self.memory[self.idx as usize + i] = self.v[i];
                    }
                }
                0x33 => {
                    let vx = self.v[x as usize];
                    self.memory[self.idx as usize] = vx / 100;
                    self.memory[self.idx as usize + 1] = (vx % 100) / 10;
                    self.memory[self.idx as usize + 2] = vx % 10;
                }
                0x1E => {
                    self.idx += self.v[x as usize] as u16;
                    if self.idx > 0xFFF {
                        self.idx %= 0x1000;
                        self.v[0xF] = 1
                    }
                }
                0x07 => self.v[x as usize] = self.delay,
                0x15 => self.delay = self.v[x as usize],
                0x18 => self.sound = self.v[x as usize],
                0x0A => {
                    eprintln!(
                        "Fx0A: pc={:0x} key_pressed={:?} key_released={:?}",
                        self.pc, self.key_pressed, self.key_released
                    );
                    if let Some(key) = self.key_released.take() {
                        self.v[x as usize] = key;
                    } else {
                        self.pc -= 2;
                    }
                }
                0x29 => self.idx = FONT_MEMORY_ADDR as u16 + self.v[x as usize] as u16,
                _ => return Err(CpuError::Opcode(opcode)),
            },
            _ => return Err(CpuError::Opcode(opcode)),
        }
        Ok(())
    }
}
