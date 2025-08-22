use std::time::Duration;
use minifb::{WindowOptions,Window,Key};
mod window;
mod cpu;
use cpu::CPU;
use eframe;
use egui;
fn main() -> Result<(), Box<dyn std::error::Error>>  {
     let options = eframe::NativeOptions {
        viewport : egui::ViewportBuilder::default().with_inner_size([2000.0,1000.0]).with_resizable(true),
        ..Default::default()
    };
    
    eframe::run_native("Chip 8 emulator", options, Box::new(|cc| Ok(Box::new(window::GUI::new(cc)))))?;
    return Ok(());
    
}
