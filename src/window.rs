use std::{fmt::format, path::PathBuf};

use crate::cpu::{self, CPU};
use eframe::{App, Frame, egui};
use egui::{Color32, ColorImage, Margin, RichText, TextureHandle, TextureOptions, Vec2};
use rfd::FileDialog;
use tinyfiledialogs;

pub struct GUI {
    chip8: CPU,
    is_playing: u8,
    texture: Option<TextureHandle>,
    rom_loaded: bool,
}

impl GUI {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let mut chip8 = CPU::new();

        return Self {
            chip8,
            is_playing: 1,
            texture: None,
            rom_loaded: false,
        };
    }
    pub fn display_to_color_image(&mut self) -> ColorImage {
        let size = [64, 32];

        let color_array: Vec<Color32> = self
            .chip8
            .gfx
            .iter()
            .map(|&pixel| {
                if (pixel) == 0 {
                    Color32::DARK_GREEN
                } else {
                    Color32::WHITE
                }
            })
            .collect();

        return ColorImage {
            size: size,
            source_size: Vec2::new(64.0, 32.0),
            pixels: color_array,
        };
    }
}

impl App for GUI {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut Frame) {
        let keys = [
            egui::Key::X,
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Q,
            egui::Key::W,
            egui::Key::E,
            egui::Key::A,
            egui::Key::S,
            egui::Key::D,
            egui::Key::Z,
            egui::Key::C,
            egui::Key::Num4,
            egui::Key::R,
            egui::Key::F,
            egui::Key::V,
        ];
        ctx.set_cursor_icon(egui::CursorIcon::Default);
        let mut play_button_label = "Play";
        ctx.input(|reader| {
            for (i, key) in keys.iter().enumerate() {
                self.chip8.keypad[i] = reader.key_down(*key);
            }
        });
        if self.is_playing == 1 {
            play_button_label = "Pause";
            for _ in 0..10 {
                if (self.rom_loaded) {
                    self.chip8.cycle();
                }
            }
        } else {
            play_button_label = "Play";
        }

        if (self.chip8.delay_timer > 0) {
            self.chip8.delay_timer -= 1;
        }

        let image = self.display_to_color_image();

        let texture = self.texture.get_or_insert_with(|| {
            ctx.load_texture("chip8", image.clone(), TextureOptions::NEAREST)
        });

        texture.set(image, egui::TextureOptions::NEAREST);

        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::Frame::none().inner_margin(10.0).show(ui, |ui| {
                ui.horizontal(|ui2| {
                    let play_button =
                        ui2.add_sized([100.0, 25.0], egui::Button::new(play_button_label));
                    ui2.add_space(20.0);
                    let file_picker =
                        ui2.add_sized([100.0, 25.0], egui::Button::new("Select a file"));
                    ui2.add_sized([100.0,25.0] ,egui::Label::new("(Press tab to move around if cursor disappears)"));
                    if play_button.clicked() {
                        self.is_playing ^= 1;
                    }
                    if file_picker.clicked() {
                        let result = tinyfiledialogs::open_file_dialog("Select a file", "", None);
                        if let Some(file) = result {
                            println!("{:?}", file);
                            self.chip8.load_rom(&file);
                            self.rom_loaded = true;
                        } else {
                            println!("An error occurred");
                        }
                    }
                })
            })
        });

        let mut count = 0x0;
        egui::SidePanel::right("right_panel").show(ctx, |ui| {
            let data = [
                ("Program Counter", format!("0x{:X}", self.chip8.pc)),
                ("Index Register", format!("0x{:X}", self.chip8.i)),
                ("Stack Pointer", format!("{}", self.chip8.sp)),
                ("Delay Timer", format!("{}", self.chip8.delay_timer)),
                ("Sound Timer", format!("{}", self.chip8.sound_timer)),
            ];
            egui::Frame::none().stroke(egui::Stroke::NONE).show(ui,|ui| {
                egui::Frame::none().outer_margin(10.0).show(ui, |ui| {
                    ui.heading("CPU State");
                });
                egui::Frame::none().inner_margin(40.0).show(ui, |ui| {
                    egui::Grid::new("cpu_state")
                        .min_col_width(70.0)
                        .spacing([10.0, 20.0])
                        .show(ui, |ui2| {
                            for idx in (0..=4) {
                                ui2.label(
                                    RichText::new(format!("{}",data[idx].0))
                                    .size(15.0),
                                );
                                ui2.label(
                                    RichText::new(format!("{}",data[idx].1))
                                    .size(15.0),
                                );
                                ui2.end_row();
                            }
                        })
                })
            });
            egui::Frame::none().stroke(egui::Stroke::NONE).show(ui,|ui| {
                egui::Frame::none().outer_margin(10.0).show(ui, |ui| {
                    ui.heading("General Purpose Registers");
                });
                egui::Frame::none().inner_margin(40.0).show(ui, |ui| {
                    egui::Grid::new("registers")
                        .min_col_width(70.0)
                        .spacing([10.0, 20.0])
                        .show(ui, |ui2| {
                            for idx in (1..=8) {
                                ui2.label(
                                    RichText::new(format!(
                                        "V{:X}: 0x{:X}",
                                        count, self.chip8.v[count]
                                    ))
                                    .size(15.0),
                                );
                                count += 1;
                                ui2.label(
                                    RichText::new(format!(
                                        "V{:X}: 0x{:X}",
                                        count, self.chip8.v[count]
                                    ))
                                    .size(15.0),
                                );
                                count += 1;
                                ui2.end_row();
                            }
                        })
                })
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let size = egui::Vec2::new(1200.0, 700.0);
            ui.add(egui::Image::new((texture.id(), size)).fit_to_exact_size(size));
        });

        ctx.request_repaint();
    }
}
