use std::fs::File;
use std::io::Read;

const CHIP8_FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80  // F
];

pub struct Chip8 {
	pub opcode: u16,
	pub display_array: [bool; 64 * 32],
	pub memory_array: [u8; 4096],
	pub registers_array: [u8; 16],
	pub index_register: u16,
	pub program_counter: u16,
	pub delay_timer: u8,
	pub sound_timer: u8,
	pub stack: [u16; 16],
	pub stack_pointer: u8,
	pub keypad: [bool; 16],
	pub is_paused: bool,
}

use std::time::{Duration, SystemTime};
use std::thread::sleep;

impl Chip8 {
	pub fn bruh(&self, number: i32) {
		println!("{:?} {:?}", self.program_counter, number);
	}
	
	pub fn instructions_step(&mut self) {
		let high = self.memory_array[self.program_counter as usize] as u16;
		let low  = self.memory_array[self.program_counter as usize + 1] as u16;

		let opcode = (high << 8) | low;
		
		self.opcode = opcode;
		
		let x = ((opcode & 0x0F00) >> 8) as usize;
		let y = ((opcode & 0x00F0) >> 4) as usize;
		let h = (opcode & 0x000F) as usize;
		let kk = (opcode & 0xFF) as u8;
		let nnn = (opcode & 0x0FFF) as u16;
		
		match self.opcode & 0xF000 {
			0x0000 =>  {
				match self.opcode & 0x000F {
					0x0000 => {
						self.display_array = [false; 64 * 32];
						self.program_counter += 2;
						//should_redraw = 1;
					}
					0x000E => {
						//self.stack_pointer -= 1;
						self.stack_pointer = self.stack_pointer.wrapping_sub(1);
						
						self.program_counter = self.stack[self.stack_pointer as usize] + 2;
					}
					_ => {
						panic!("Invalid instruction")
					}
				}
			}
			0x1000 =>  {
				self.program_counter = nnn;
			}
			0x2000 =>  {
				self.stack[self.stack_pointer as usize] = self.program_counter;
				//self.stack_pointer += 1;
				self.stack_pointer = self.stack_pointer.wrapping_add(1);
				
				self.program_counter = nnn;
			}
			0x3000 =>  {
				if self.registers_array[x] == kk {
					self.program_counter += 4;
				} else {
					self.program_counter += 2;
				}
			}
			0x4000 =>  {
				if self.registers_array[x] != kk {
					self.program_counter += 4;
				} else {
					self.program_counter += 2;
				}
			}
			0x5000 =>  {
				if self.registers_array[x] == self.registers_array[y] {
					self.program_counter += 4;
				} else {
					self.program_counter += 2;
				}
			}
			0x6000 =>  {
				self.registers_array[x] = kk;
				self.program_counter += 2;
			}
			0x7000 =>  {
				self.registers_array[x] = self.registers_array[x].wrapping_add(kk);
				//self.registers_array[x] += kk;
				
				self.program_counter += 2;
			}
			0x8000 =>  {
				match self.opcode & 0x000F {
					0x0000 => {
						self.registers_array[x] = self.registers_array[y];

						self.program_counter += 2;
					}
					0x0001 => {
						self.registers_array[x] = self.registers_array[x] | self.registers_array[y];
																		  //or
						self.program_counter += 2;
					}
					0x0002 => {
						self.registers_array[x] = self.registers_array[x] & self.registers_array[y];
																		  //and
						self.program_counter += 2;
					}
					0x0003 => {
						self.registers_array[x] = self.registers_array[x] ^ self.registers_array[y];
																		  //xor
						self.program_counter += 2;
					}
					0x0004 => {
						let sum = self.registers_array[x].overflowing_add(self.registers_array[y]);
						let (true_sum, carry_flag) = sum;
						self.registers_array[x] = true_sum;
						
						if carry_flag == true {
							self.registers_array[15] = 1
						} else {
							self.registers_array[15] = 0
						}
						
						self.program_counter += 2;
					}
					0x0005 => {
						if self.registers_array[x] > self.registers_array[y] {
							self.registers_array[15] = 1;
						} else {
							self.registers_array[15] = 0;
						}
						//self.registers_array[x] -= self.registers_array[y];
						self.registers_array[x] = self.registers_array[x].wrapping_sub(self.registers_array[y]);
						self.program_counter += 2;
					}
					0x0006 => {
						if (self.registers_array[x] & 0x1) == 1 {
							self.registers_array[15] = 1;
						} else {
							self.registers_array[15] = 0;
						}
						self.registers_array[x] >>= 1;
						self.program_counter += 2;
					}
					0x0007 => {
						if self.registers_array[y] > self.registers_array[x] {
							self.registers_array[15] = 1;
						} else {
							self.registers_array[15] = 0;
						}
						self.registers_array[x] = self.registers_array[y].wrapping_sub(self.registers_array[x]);
						self.program_counter += 2;
					}
					0x000E => {
						if ((self.registers_array[x] & 0x80) >> 7) == 1 {
							self.registers_array[15] = 1;
						} else {
							self.registers_array[15] = 0;
						}
						self.registers_array[x] <<= 1;
						self.program_counter += 2;
					}
					_ => {
						panic!("Invalid instruction")
					}
				}
			}
			0x9000 => {
				if self.registers_array[x] != self.registers_array[y] {
					self.program_counter += 4;
				} else {
					self.program_counter += 2;
				}
			}
			0xA000 => {
				self.index_register = nnn;
				self.program_counter += 2;
			}
			0xB000 => {
				//self.program_counter = nnn + (self.registers_array[0]) as u16;
				self.program_counter = nnn.wrapping_add((self.registers_array[0]) as u16);
			}
			0xC000 => {
				//let mut rng = rand::rng();

				//self.registers_array[x] = rng.random::<u8>() & kk;
				self.registers_array[x] = 100 & kk;
				self.program_counter += 2;
			}
			0xD000 => {
				//graphics
				let coord_x = self.registers_array[x] as usize;
				let coord_y = self.registers_array[y] as usize;
				for sprite_row in 0..h {
					let one_row_byte = self.memory_array[(self.index_register + sprite_row as u16) as usize];
					let coords = (sprite_row + coord_y) * 64 + coord_x;
					
					for bit in 0..8 {
						let pixel_bit = one_row_byte & (0x80 >> bit);
						let pixel_bit = pixel_bit != 0;
						let output_pixel = pixel_bit ^ self.display_array[coords + bit];
						if output_pixel == false {
							self.registers_array[15] = 1;
						} /*else {
							self.registers_array[15] = 0;
						}*/
						self.display_array[coords + bit] = output_pixel;
					}
				}
				//should_redraw = 1;
				self.program_counter += 2;
			}
			0xE000 => {
				match opcode & 0x00FF {
					0x9E => {
						if self.keypad[self.registers_array[x] as usize] {
							self.program_counter += 2;
						}
					}
					0xA1 => {
						if !self.keypad[self.registers_array[x] as usize] {
							self.program_counter += 2;
						}
					}
					_ => {panic!("Invalid instruction")}
				}
				//key
				self.program_counter += 2;
			}
			0xF000 => {
				match self.opcode & 0x00FF {
					0x0007 => {
						self.registers_array[x] = self.delay_timer;
						self.program_counter += 2;
					}
					0x0A => {
						//key
						println!("NOT IMPLEMENTED YET, YIKES");
						//WAIT FOR KEY AND STORE VALUE IN Vx
						//self.program_counter += 2;
					}
					0x0015 => {
						self.delay_timer = self.registers_array[x];
						self.program_counter += 2;
					}
					0x0018 => {
						self.sound_timer = self.registers_array[x];
						self.program_counter += 2;
					}
					0x001E => {
						//self.index_register += self.registers_array[x] as u16;
						self.index_register = self.index_register.wrapping_add(self.registers_array[x] as u16);
						self.program_counter += 2;
					}
					0x0029 => {
						//self.index_register = self.registers_array[x * 5] as u16;
						self.index_register = (self.registers_array[x] as u16) * 5;
						self.program_counter += 2;
					}
					0x0033 => {
						let n = self.registers_array[x];
						let x_hund = n / 100;
						let x_tent = (n - (x_hund * 100)) / 10;
						let x_sing = n - ((x_hund * 100) +(x_tent * 10));
						
						self.memory_array[self.index_register as usize] = x_hund as u8;
						self.memory_array[self.index_register as usize + 1] = x_tent as u8;
						self.memory_array[self.index_register as usize + 2] = x_sing as u8;
						
						self.program_counter += 2;
					}
					0x0055 => {
						for n in 0..=x {
							self.memory_array[(self.index_register + n as u16) as usize] = self.registers_array[n];
						}
						self.program_counter += 2;
					}
					0x0065 => {
						for n in 0..=x {
							self.registers_array[n] = self.memory_array[(self.index_register + n as u16) as usize];
						}
						self.program_counter += 2;
					}
					_ => {
						panic!("Invalid instruction")
					}
				}
			}
			_ => {
				panic!("Invalid instruction")
			}
		}
		
		if self.delay_timer != 0 {
			self.delay_timer -= 1;
		}
		if self.sound_timer != 0 {
			self.sound_timer -= 1;
		}
		
	}
	
	pub fn step_until_input(&mut self) {
		loop {
			let high = self.memory_array[self.program_counter as usize] as u16;
			let low  = self.memory_array[self.program_counter as usize + 1] as u16;

			let opcode = (high << 8) | low;
			self.opcode = opcode;
			//let opcode2 = opcode & 0xF000;
			//let opcode3 = opcode & 0x00FF;
				//my CAT coded this line right here
			
				//if (opcode2 == 0xE000) || (opcode == ikojjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjlllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllllc)
			
			let is_ex9e = opcode & 0xF0FF == 0xE09E;
        let is_exa1 = opcode & 0xF0FF == 0xE0A1;
        let is_fx0a = opcode & 0xF0FF == 0xF00A;

        if is_ex9e || is_exa1 || is_fx0a {
            break; // stop before executing input instruction
        }

			self.instructions_step();
			
		}
	}

	/*pub fn save_state(&mut self) -> std::io::Result<()> {
		self.is_paused = true;
		let ss_file_name = SystemTime::now();
		
		let mut f = File::create(ss_file_name);
		
		
		Ok(())
	}*/
}

pub fn load_values(filename: &str) -> Chip8 {
//pub fn load_values() -> Chip8 {
	let mut chip8 = Chip8 {
		opcode: 0,
        display_array: [true; 64 * 32],
        memory_array: [0; 4096],
        registers_array: [0; 16],
        index_register: 0,
        program_counter: 0x200,
        delay_timer: 0,
        sound_timer: 0,
        stack: [0; 16],
        stack_pointer: 0,
        keypad: [false; 16],
        is_paused: true,
	};
	
	//load font set to 0 -> 80
	for (i, &byte) in CHIP8_FONTSET.iter().enumerate() {
        chip8.memory_array[i] = byte;
	}
	
	//load rom into 0x200 -> 
	
	let mut file = File::open(filename).expect("cant open ROM file");
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).expect("cant read ROM file");

    for (i, &byte) in buffer.iter().enumerate() {
		chip8.memory_array[0x200 + i] = byte;
    }

	return chip8;
}

pub fn load_rom(chip8: &mut Chip8, filep: &String) -> bool {
	//load rom into 0x200 -> 
	
	let mut file = match File::open(filep) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("!! Failed to open ROM file '{}': {}", filep, error);
            return false;
        }
    };

    let mut buffer = Vec::new();
    match file.read_to_end(&mut buffer) {
        Ok(_) => {},
        Err(error) => {
            eprintln!("!! Failed to read ROM file '{}': {}", filep, error);
            return false;
        }
    };

    for (i, &byte) in buffer.iter().enumerate() {
        chip8.memory_array[0x200 + i] = byte;
    }

    true
}
