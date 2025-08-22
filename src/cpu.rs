use rand::Rng;
use std::fs::File;
use std::io::Read;
//creating the cpu struct holding all the attributes of any cpu's working
pub struct CPU {
    pub memory: [u8; 4096], // our wram from which we will get data for processing
    pub v: [u8; 16], // this is our cpu registers used to quick calculation ,they hold data for short time purely for quick access
    pub i: u16, // this works as a pointer in memory telling the cpu where to start taking from a data from the memory for a certain process
    pub pc: u16, // this works as pointer in the memory telling the cpu which opcode to execute
    pub gfx: [u8; 64 * 32], //this array is responsible for display
    pub delay_timer: u8, // used for tick speed goes from 60 to 0 in 1 second (60Hz)
    pub sound_timer: u8, // similar to delay timer but for sound
    pub stack: [u16; 16], // a lifo structure used for storing subroutines/function calls
    pub sp: u8, // since we are not actually implementing a lifo structure we used this pointer over our stack array
    pub keypad: [bool; 16], // a keypad array each index for a key and represents whether the key is pressed or not using true or false state
    pub draw_flag: bool,
}

impl CPU {
    pub fn new() -> Self {
        //initiliasing the cpu struct with initial zero values
        let mut cpu = CPU {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            gfx: [0; 64 * 32],
            delay_timer: 0,
            sound_timer: 0,
            stack: [0; 16],
            sp: 0,
            keypad: [false; 16],
            draw_flag: false,
        };
        cpu.pc = 0x200;
        cpu.load_fontset(); // loading the fontset
        return cpu;
    }

    fn load_fontset(&mut self) {
        // the original chip 8 only include the given letters and characters
        let fontset: [u8; 80] = [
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
            0xF0, 0x80, 0xF0, 0x80, 0x80, // F
        ];
        //loading the fonts starting from address 0x50(convention) in the memory
        for (i, font) in fontset.iter().enumerate() {
            self.memory[0x50 + i] = *font;
        }
    }
    pub fn load_rom(&mut self, filename: &str) {
        //reading the file
        let mut new_cpu = CPU {
            memory: [0; 4096],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            gfx: [0; 64 * 32],
            delay_timer: 0,
            sound_timer: 0,
            stack: [0; 16],
            sp: 0,
            keypad: [false; 16],
            draw_flag: false,
        };
        self.memory = new_cpu.memory;
        self.v = new_cpu.v;
        self.i = new_cpu.i;
        self.pc = new_cpu.pc;
        self.gfx = new_cpu.gfx;
        self.delay_timer = new_cpu.delay_timer;
        self.sound_timer = new_cpu.sound_timer;
        self.stack = new_cpu.stack;
        self.sp = new_cpu.sp;
        self.keypad = new_cpu.keypad;
        self.draw_flag = new_cpu.draw_flag;

        self.load_fontset();
        let mut file = File::open(filename).expect("File could not be found");
        let mut buffer = Vec::new();
        //loading the contents in the buffer
        file.read_to_end(&mut buffer)
            .expect("Error while reading the file");
        //loading the rom data into the memory starting from 0x200(convention)
        for (i, opcode) in buffer.iter().enumerate() {
            self.memory[0x200 + i] = *opcode;
        }
    }

    pub fn execute(&mut self, opcode: u16) {
        //okay in this we are extracting the first nibble or 4 bits of the instruction
        // as this nibble is the opcode telling us what sort of operation it is
        // for eg :-
        //0x1000 -
        //  0x00E0 - clear the screen
        //  0x00EE - return from a subroutine or function
        //0x6XNN - set the value NN to register VX
        //the process of extracting is fairly simple
        //all we are doing is a logical AND to fetch the set bits in the opcode by using a 0xF000 or 1111 0000 0000 0000
        let first_nibble = opcode & 0xF000;
        match first_nibble {
            0x0000 => {
                let second_nibble = opcode & 0x00FF;
                match second_nibble {
                    0xEE => {
                        //returning from a subroutine
                        self.sp -= 1;
                        self.pc = self.stack[self.sp as usize];
                    }
                    0xE0 => {
                        //clear the screen
                        self.gfx = [0; 2048];

                        self.draw_flag = true;
                    }
                    _ => {
                        println!("an invalid 0x1000 instruction found");
                    }
                }
            }
            0x1000 => {
                //jumping to address NNN from opcode 0x1NNN
                let address = opcode & 0x0FFF;
                self.pc = address;
            }
            0xA000 => {
                // setting value to index register
                let value = opcode & 0x0FFF;
                self.i = value;
            }
            0x2000 => {
                //calling a subroutine at NNN from opcode 0x2NNN
                let address = opcode & 0x0FFF;
                self.stack[self.sp as usize] = self.pc;
                self.pc = address;
                self.sp += 1;
            }
            0x6000 => {
                //setting a value NN to register VX from opcode 0x6XNN
                let register = (opcode & 0x0F00) >> 8;
                let value = opcode & 0x00FF;
                self.v[register as usize] = value as u8;
            }
            0x7000 => {
                //adding a value NN to the register VX from opcode 0x7XNN
                let register = (opcode & 0x0F00) >> 8;
                let value = opcode & 0x00FF;
                self.v[register as usize] = self.v[register as usize].wrapping_add(value as u8);
            }
            0xD000 => {
                //okay this is a bit challenging
                //so in this match arm
                // we are basically drawing a sprite of height N at Vx and Vy from the opcode 0xDXYN
                // so first extracting the value of x and y respectively from the opcode
                let x_address = (opcode & 0x0F00) >> 8;
                let y_address = (opcode & 0x00F0) >> 4;
                // and now finding the their actual value from the registers
                let x_value = self.v[x_address as usize] as u16;
                let y_value = self.v[y_address as usize] as u16;
                //extracting the height of the sprite from the opcode
                let height = opcode & 0x000F;
                //setting the collision to 0
                self.v[0xF] = 0;
                //now going in the each row in the sprite starting from bottom
                for row in 0..height {
                    //loading the sprite byte from the index register
                    let sprite_byte = self.memory[self.i as usize + row as usize];
                    //making a bitmask
                    let mut mask = 0b10000000;
                    for bit in 0..8 {
                        let pixel = (sprite_byte & mask) >> (7 - bit);
                        let y_coord = (y_value + (row)) % 32;
                        let x_coord = (x_value + bit) % 64;

                        let index = (y_coord * 64 + x_coord) as usize;

                        if pixel == 1 {
                            if self.gfx[index] == 1 {
                                self.v[0xF] = 1;
                            }
                            self.gfx[index] ^= 1;
                        }
                        mask >>= 1;
                    }
                }
                self.draw_flag = true;
            }
            0x3000 => {
                let register = (opcode & 0x0F00) >> 8;
                let value = opcode & 0x00FF;
                if self.v[register as usize] == value as u8 {
                    self.pc += 2;
                }
            }
            0x4000 => {
                let register = (opcode & 0x0F00) >> 8;
                let value = opcode & 0x00FF;
                if self.v[register as usize] != value as u8 {
                    self.pc += 2;
                }
            }
            0x5000 => {
                let register_x = (opcode & 0x0F00) >> 8;
                let register_y = (opcode & 0x00F0) >> 4;

                if self.v[register_x as usize] == self.v[register_y as usize] {
                    self.pc += 2;
                }
            }
            0x9000 => {
                let register_x = (opcode & 0x0F00) >> 8;
                let register_y = (opcode & 0x00F0) >> 4;

                if self.v[register_x as usize] != self.v[register_y as usize] {
                    self.pc += 2;
                }
            }
            0xC000 => {
                let value = (opcode & 0x00FF);
                let register = (opcode & 0x0F00) >> 8;
                let mut rng = rand::rng();
                let random_number = rng.random_range(0..=255) & value;
                self.v[register as usize] = random_number as u8;
            }
            0x8000 => {
                let last_nibble = (opcode & 0x000F);
                let register_x = (opcode & 0x0F00) >> 8;
                let register_y = (opcode & 0x00F0) >> 4;
                match last_nibble {
                    0x0 => {
                        self.v[register_x as usize] = self.v[register_y as usize];
                    }
                    0x1 => {
                        self.v[register_x as usize] |= self.v[register_y as usize];
                    }
                    0x2 => {
                        self.v[register_x as usize] &= self.v[register_y as usize];
                    }
                    0x3 => {
                        self.v[register_x as usize] ^= self.v[register_y as usize];
                    }
                    0x4 => {
                        let (sum, carry) = self.v[register_x as usize]
                            .overflowing_add(self.v[register_y as usize]);
                        self.v[register_x as usize] = sum;
                        self.v[0xF] = if carry { 1 } else { 0 };
                    }
                    0x5 => {
                        let (result, did_borrow) = self.v[register_x as usize]
                            .overflowing_sub(self.v[register_y as usize]);
                        self.v[register_x as usize] = result;
                        self.v[0xF] = if did_borrow { 0 } else { 1 };
                    }
                    0x7 => {
                        let (result, did_borrow) = self.v[register_y as usize]
                            .overflowing_sub(self.v[register_x as usize]);
                        self.v[register_x as usize] = result;
                        self.v[0xF] = if did_borrow { 0 } else { 1 };
                    }
                    0x6 => {
                        self.v[register_x as usize] = self.v[register_y as usize];
                        self.v[0xF] = self.v[register_x as usize] & 1;
                        self.v[register_x as usize] >>= 1;
                    }
                    0xE => {
                        self.v[register_x as usize] = self.v[register_y as usize];
                        self.v[0xF] = (self.v[register_x as usize] & (1 << 7)) >> 7;
                        self.v[register_x as usize] <<= 1;
                    }
                    _ => {
                        println!("invalid 0x8000 opcode");
                    }
                }
            }
            0xB000 => {
                let value = opcode & 0x0FFF;
                self.pc = value + (self.v[0] as u16);
            }
            0xE000 => {
                let last_byte = (opcode & 0x00FF);
                let key = self.v[((opcode & 0x0F00) >> 8) as usize];
                match last_byte {
                    0x9E => {
                        println!("{}", key);
                        if self.keypad[key as usize] == true {
                            self.pc += 2;
                        }
                    }
                    0xA1 => {
                        if self.keypad[key as usize] == false {
                            self.pc += 2;
                        }
                    }
                    _ => {
                        println!("invalid 0xE000 opcode");
                    }
                }
            }
            0xF000 => {
                let register = ((opcode & 0x0F00) >> 8) as usize;
                let last_byte = (opcode & 0x00FF);
                match last_byte {
                    0x1E => {
                        self.i = self.i.overflowing_add(self.v[register as usize] as u16).0;
                    }
                    0x0A => {
                        let key = self.v[register as usize];
                        if self.keypad[key as usize] == true {
                            self.pc += 2;
                        }
                    }
                    0x29 => {
                        self.i = self.v[register as usize] as u16;
                    }
                    0x33 => {
                        let mut number = self.v[register as usize];
                        self.memory[self.i as usize] = (number / 100) as u8;
                        self.memory[(self.i + 1) as usize] = ((number / 10) % 10) as u8;
                        self.memory[(self.i + 2) as usize] = (number % 10) as u8;
                    }
                    0x55 => {
                        for idx in 0..=register {
                            self.memory[(self.i as usize) + idx] = self.v[idx] as u8;
                        }
                    }
                    0x65 => {
                        for idx in 0..=register {
                            self.v[idx] = self.memory[(self.i as usize) + idx];
                        }
                    }
                    0x07 => {
                        self.v[register as usize] = self.delay_timer;
                    }
                    0x15 => {
                        self.delay_timer = self.v[register as usize] as u8;
                    }
                    0x18 => {
                        self.sound_timer = self.v[register as usize] as u8;
                    }

                    _ => {
                        println!("invalid 0xF000 opcode");
                    }
                }
            }
            _ => {
                println!("invalid opcode");
            }
        }
    }

    pub fn cycle(&mut self) {
        //main cpu loop fetch->decode->execute
        //FETCH
        //since on index in memory is 8 bits or 1 byte
        //and a single instruction is 2 bytes or 16 bits long
        // we are gonna combine two consecutive elements (u8)
        //into a single u16 number
        //we take the first element or the high byte,convert it into u16 and shift it by 8 bits to make space for low byte
        //then we take the next element convert it into u16 and OR them to set the unset bits in high byte present in low byte
        let high = (self.memory[self.pc as usize] as u16) << 8;
        let low = (self.memory[(self.pc + 1) as usize] as u16);
        //DECODE
        let opcode = high | low;
        self.pc += 2;
        //EXECUTE
        //calling the main execute function response for executing the instruction
        self.execute(opcode);
        

        //move on to the next instruction when opcode isnt JMP
    }
}
