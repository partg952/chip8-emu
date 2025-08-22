# Chip-8 Emulator  

<img width="1918" height="1002" alt="2b0d1e64-7a96-4373-91b9-6422ab1e5cf5" src="https://github.com/user-attachments/assets/12640a1b-cfec-4dce-a1d6-16e2d51a340c" />


A CHIP-8 emulator written in **Rust** with a modern GUI built using **egui**.  
This project aims to accurately emulate the CHIP-8 virtual machine while providing debugging tools such as register inspection and CPU state visualization.  

---

## ✨ Features  
- ✅ Full CHIP-8 instruction set support  
- ✅ Graphical display with **egui**  
- ✅ Load and run CHIP-8 ROMs  
- ✅ Pause and resume execution  
- ✅ Debugging panel showing:  
  - Program Counter (PC)  
  - Index Register (I)  
  - Stack Pointer  
  - Timers (delay & sound)  
  - General-purpose registers (V0–VF)  
- ✅ Keypad input handling  
- ✅ ROM selector (file picker)  

---

## 🖼 Example  
Running the [**Timendus’ CHIP-8 Test Suite**](https://github.com/Timendus/chip8-test-suite) shows proper rendering and state management:  

<img width="1918" height="1002" alt="2b0d1e64-7a96-4373-91b9-6422ab1e5cf5" src="https://github.com/user-attachments/assets/aec3874e-5426-418e-8d42-8714f7400b64" />


---

## 🚀 Getting Started  

### Prerequisites  
- [Rust](https://www.rust-lang.org/) (latest stable version)  
- Cargo package manager (comes with Rust)  

### Build & Run  
```bash
# Clone the repository
git clone https://github.com/yourusername/chip8-emulator.git
cd chip8-emulator

# Build the project
cargo build --release

# Run the emulator
cargo run --release
