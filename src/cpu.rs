use rand;
use std::u8;

pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 32;
pub const SCALE: usize = 10;

pub const RESERVED: usize = 0x200;

pub struct CpuChip8 {
    current_opcode_: u16,
    memory_: [u8; 4096],
    v_register_: [u8; 16],
    index_register_: u16,
    program_counter_: u16,
    delay_timer_: u8,
    sound_timer_: u8,
    stack_: [u16; 16],
    stack_pointer_: u16,
    pub display_: [bool; 64 * 32],
    pub keys_: [bool; 16],
    pub draw_flag: bool,
}
impl CpuChip8 {
    pub fn init(gamepath: &str) -> Self {
        const CHIP8_FONTSET: [u8; 80] = [
            0xF0, 0x90, 0x90, 0x90, 0xF0, 0x20, 0x60, 0x20, 0x20, 0x70, 0xF0, 0x10, 0xF0, 0x80,
            0xF0, 0xF0, 0x10, 0xF0, 0x10, 0xF0, 0x90, 0x90, 0xF0, 0x10, 0x10, 0xF0, 0x80, 0xF0,
            0x10, 0xF0, 0xF0, 0x80, 0xF0, 0x90, 0xF0, 0xF0, 0x10, 0x20, 0x40, 0x40, 0xF0, 0x90,
            0xF0, 0x90, 0xF0, 0xF0, 0x90, 0xF0, 0x10, 0xF0, 0xF0, 0x90, 0xF0, 0x90, 0x90, 0xE0,
            0x90, 0xE0, 0x90, 0xE0, 0xF0, 0x80, 0x80, 0x80, 0xF0, 0xE0, 0x90, 0x90, 0x90, 0xE0,
            0xF0, 0x80, 0xF0, 0x80, 0xF0, 0xF0, 0x80, 0xF0, 0x80, 0x80,
        ];
        let mut tmp_memory = [0u8; 4096];

        tmp_memory[0x50..0x50 + CHIP8_FONTSET.len()].copy_from_slice(&CHIP8_FONTSET);

        let rom =
            std::fs::read(gamepath).expect(format!("Не вдалося прочитати {}", gamepath).as_str());

        let end_addr = RESERVED + rom.len();

        assert!(end_addr <= tmp_memory.len(), "ROM не поміщається у пам'ять");

        tmp_memory[RESERVED..end_addr].copy_from_slice(&rom);

        Self {
            current_opcode_: 0,
            memory_: tmp_memory,
            v_register_: [0; 16],
            index_register_: 0,
            program_counter_: RESERVED as u16,
            delay_timer_: 0,
            sound_timer_: 0,
            stack_: [0; 16],
            stack_pointer_: 0,
            display_: [false; 64 * 32],
            keys_: [false; 16],
            draw_flag: false,
        }
    }
    fn return_from_subroutine(&mut self) {
        if self.stack_pointer_ == 0 {
            println!("Помилка: стек порожній");
            return;
        }

        self.stack_pointer_ -= 1;
        self.program_counter_ = self.stack_[self.stack_pointer_ as usize];
    }
    fn clear_screen(&mut self) {
        self.display_.fill(false);
    }
    fn execute_opcode(&mut self, opcode: u16) {
        let nnn = opcode & 0x0FFF;
        let nn = (opcode & 0x00FF) as u8;
        let n = (opcode & 0x000F) as u8;

        let x = ((opcode & 0x0F00) >> 8) as usize;
        let y = ((opcode & 0x00F0) >> 4) as usize;

        match opcode & 0xF000 {
            0x0000 => match opcode {
                0x00E0 => self.clear_screen(),
                0x00EE => self.return_from_subroutine(),
                _ => {
                    println!("Невідомий opcode: {opcode:#06X}");
                }
            },
            0x1000 => {
                self.program_counter_ = nnn;
            }
            0x2000 => {
                self.stack_[self.stack_pointer_ as usize] = self.program_counter_;
                self.stack_pointer_ += 1;
                self.program_counter_ = nnn;
            }

            0x3000 => {
                if self.v_register_[x] == nn {
                    self.program_counter_ += 2;
                }
            }
            0x4000 => {
                if self.v_register_[x] != nn {
                    self.program_counter_ += 2;
                }
            }
            0x5000 => match n {
                0x0 => {
                    if self.v_register_[x] == self.v_register_[y] {
                        self.program_counter_ += 2;
                    }
                }
                _ => {
                    println!("Невідомий opcode: {opcode:#06X}");
                }
            },
            0x6000 => {
                self.v_register_[x] = nn;
            }

            0x7000 => {
                self.v_register_[x] = self.v_register_[x].wrapping_add(nn);
            }

            0x8000 => match n {
                0x0 => {
                    self.v_register_[x] = self.v_register_[y];
                }

                0x1 => {
                    self.v_register_[x] |= self.v_register_[y];
                }

                0x2 => {
                    self.v_register_[x] &= self.v_register_[y];
                }

                0x3 => {
                    self.v_register_[x] ^= self.v_register_[y];
                }
                0x4 => {
                    let (res, has_overflowed) =
                        self.v_register_[x].overflowing_add(self.v_register_[y]);

                    self.v_register_[0xF] = has_overflowed as u8;

                    self.v_register_[x] = res;
                }
                0x5 => {
                    let (res, has_overflowed) =
                        self.v_register_[x].overflowing_sub(self.v_register_[y]);

                    self.v_register_[0xF] = (!has_overflowed) as u8;

                    self.v_register_[x] = res;
                }
                0x6 => {
                    self.v_register_[0xF] = self.v_register_[x] & 1;
                    self.v_register_[x] >>= 1;
                }
                0x7 => {
                    let (res, has_overflowed) =
                        self.v_register_[y].overflowing_sub(self.v_register_[x]);

                    self.v_register_[0xF] = (!has_overflowed) as u8;

                    self.v_register_[x] = res;
                }
                0x8 => {
                    self.v_register_[0xF] = (self.v_register_[x] & 0x80) >> 7;
                    self.v_register_[x] <<= 1;
                }

                _ => {
                    println!("Невідомий opcode: {opcode:#06X}");
                }
            },
            0x9000 => match n {
                0x0 => {
                    if self.v_register_[x] != self.v_register_[y] {
                        self.program_counter_ += 2;
                    }
                }
                _ => {
                    println!("Невідомий opcode: {opcode:#06X}");
                }
            },

            0xA000 => {
                self.index_register_ = nnn;
            }
            0xB000 => self.program_counter_ = nnn + self.v_register_[0] as u16,
            0xC000 => {
                self.v_register_[x] = rand::random::<u8>() & nn;
            }
            0xD000 => {
                let x_pos = self.v_register_[x] as usize;
                let y_pos = self.v_register_[y] as usize;

                // VF = 0
                self.v_register_[0xF] = 0;

                for row in 0..n {
                    let sprite_byte = self.memory_[(self.index_register_ + row as u16) as usize];

                    for col in 0..8 {
                        if (sprite_byte & (0x80 >> col)) != 0 {
                            let px = (x_pos + col) % 64;
                            let py = (y_pos + row as usize) % 32;

                            let index = py * 64 + px;
                            if self.display_[index] {
                                self.v_register_[0xF] = 1;
                            }

                            self.display_[index] ^= true;
                        }
                    }
                }
                self.draw_flag = true;
            }
            0xE000 => match nn {
                0x9E => {
                    let key = self.v_register_[x] as usize;
                    if key < 16 && self.keys_[key] {
                        self.program_counter_ += 2
                    }
                }
                0xA1 => {
                    let key = self.v_register_[x] as usize;
                    if key < 16 && !self.keys_[key] {
                        self.program_counter_ += 2
                    }
                }
                _ => {
                    println!("Невідомий opcode: {opcode:#06X}");
                }
            },
            0xF000 => match nn {
                0x29 => self.index_register_ = 0x50 + 0x5 * self.v_register_[x] as u16,
                0x07 => {
                    self.v_register_[x] = self.delay_timer_;
                }
                0x15 => {
                    self.delay_timer_ = self.v_register_[x];
                }
                0x18 => {
                    self.sound_timer_ = self.v_register_[x];
                }
                0x1E => {
                    self.index_register_ += self.v_register_[x] as u16;
                }
                0x33 => {
                    let ind = self.index_register_ as usize;
                    self.memory_[ind] = self.v_register_[x] / 100;
                    self.memory_[ind + 1] = self.v_register_[x] % 100 / 10;
                    self.memory_[ind + 2] = self.v_register_[x] % 10;
                }
                0x55 => {
                    for i in 0..=x {
                        self.memory_[self.index_register_ as usize + i] = self.v_register_[i];
                    }
                }
                0x0A => {
                    let mut pressed = false;

                    for i in 0..16 {
                        if self.keys_[i] {
                            self.v_register_[x] = i as u8;
                            pressed = true;
                            break;
                        }
                    }

                    if !pressed {
                        self.program_counter_ -= 2;
                    }
                }
                0x65 => {
                    for i in 0..x {
                        self.v_register_[i] = self.memory_[self.index_register_ as usize + i];
                    }
                }
                _ => {
                    println!("Невідомий opcode: {opcode:#06X}");
                }
            },

            _ => {
                println!("Невідомий opcode: {opcode:#06X}");
            }
        }
    }
    pub fn tick(&mut self) {
        if self.delay_timer_ > 0 {
            self.delay_timer_ -= 1;
        }

        if self.sound_timer_ > 0 {
            self.sound_timer_ -= 1;
        }
    }

    pub fn run_cycle(&mut self) {
        let pc = self.program_counter_ as usize;

        self.current_opcode_ = ((self.memory_[pc] as u16) << 8) | self.memory_[pc + 1] as u16;

        self.program_counter_ += 2;

        self.execute_opcode(self.current_opcode_);
    }
}
