use eframe::egui;
use rainforest_biological_study::entities::{AnimalType, Entity, InsectType};
use rainforest_biological_study::logging::LogType;
use rainforest_biological_study::simulation::Simulation;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1600.0, 1000.0])
            .with_title("Rainforest Biological Study"),
        ..Default::default()
    };

    eframe::run_native(
        "Rainforest Emulator",
        options,
        Box::new(|_cc| Box::new(RainforestApp::new())),
    )
}

struct RainforestApp {
    simulation: Simulation,
    current_tab: usize,
}

impl RainforestApp {
    fn new() -> Self {
        Self {
            simulation: Simulation::new(100, 100, None),
            current_tab: 0,
        }
    }
}

impl eframe::App for RainforestApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.simulation.update();

        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.current_tab == 0, "Simulation")
                    .clicked()
                {
                    self.current_tab = 0;
                }
                if ui.selectable_label(self.current_tab == 1, "Logs").clicked() {
                    self.current_tab = 1;
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_tab {
                0 => self.show_simulation_tab(ui),
                1 => self.show_logs_tab(ui),
                _ => {}
            }
        });
    }
}

impl RainforestApp {
    fn show_simulation_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let available = ui.available_size();
            let canvas_width = available.x - 150.0;
            let canvas_size = egui::Vec2::new(canvas_width.max(100.0), available.y);
            let (rect, _response) = ui.allocate_exact_size(canvas_size, egui::Sense::click());

            let painter = ui.painter();
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(20, 50, 20));

            let world_w = self.simulation.world.width as f32;
            let world_h = self.simulation.world.height as f32;

            for entity in self.simulation.entities.iter() {
                let pos = entity.get_position();
                let normalized_x = (pos.0 as f32 / world_w).clamp(0.0, 1.0);
                let normalized_y = (pos.1 as f32 / world_h).clamp(0.0, 1.0);
                let screen_x = rect.left() + normalized_x * rect.width();
                let screen_y = rect.top() + normalized_y * rect.height();

                let (color, size) = match entity {
                    Entity::Tree(_) => (egui::Color32::from_rgb(0, 150, 0), 4.0),
                    Entity::Insect(i) => match i.insect_type {
                        InsectType::Bee => (egui::Color32::from_rgb(255, 200, 0), 3.0),
                        InsectType::Ant => (egui::Color32::from_rgb(100, 50, 0), 2.0),
                        InsectType::Butterfly => (egui::Color32::from_rgb(255, 100, 200), 3.0),
                        InsectType::Beetle => (egui::Color32::from_rgb(150, 75, 0), 3.0),
                        InsectType::Spider => (egui::Color32::from_rgb(150, 0, 0), 3.5),
                        InsectType::Fly => (egui::Color32::from_rgb(150, 150, 150), 2.0),
                        InsectType::Moth => (egui::Color32::from_rgb(200, 150, 200), 2.5),
                        InsectType::Grasshopper => (egui::Color32::from_rgb(100, 200, 0), 3.0),
                    },
                    Entity::Animal(a) => match a.animal_type {
                        AnimalType::Bird => (egui::Color32::from_rgb(100, 150, 255), 5.0),
                        AnimalType::Frog => (egui::Color32::from_rgb(0, 200, 0), 4.5),
                        AnimalType::Lizard => (egui::Color32::from_rgb(150, 200, 100), 4.0),
                        AnimalType::Monkey => (egui::Color32::from_rgb(150, 100, 50), 5.5),
                    },
                    Entity::Cloud(_) => (egui::Color32::from_rgb(200, 200, 200), 8.0),
                };

                painter.circle_filled(egui::Pos2::new(screen_x, screen_y), size, color);
            }

            ui.add_space(10.0);

            ui.vertical(|ui| {
                ui.set_width(140.0);
                ui.group(|ui| {
                    ui.heading("Controls");
                    ui.vertical(|ui| {
                        if ui
                            .button(if self.simulation.is_paused {
                                "▶ Play"
                            } else {
                                "⏸ Pause"
                            })
                            .clicked()
                        {
                            self.simulation.toggle_pause();
                        }
                        ui.add_space(5.0);
                        ui.label("Speed:");
                        let mut speed = self.simulation.tick_speed;
                        ui.add(egui::Slider::new(&mut speed, 0.1..=10.0));
                        self.simulation.set_tick_speed(speed);
                        ui.add_space(5.0);
                        ui.label(format!("Time: {}", self.simulation.time.format_time()));
                        ui.label(format!("Tick: {}", self.simulation.time.total_ticks));
                        ui.label(format!("Entities: {}", self.simulation.entities.len()));
                    });
                });
            });
        });
    }

    fn show_logs_tab(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.group(|ui| {
                ui.heading("Event Log");
                let logs = self.simulation.logger.get_logs();
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        for entry in logs.iter().rev().take(500) {
                            let color = match entry.log_type {
                                LogType::Event => egui::Color32::from_rgb(200, 200, 200),
                                LogType::Metric => egui::Color32::from_rgb(100, 150, 255),
                                LogType::System => egui::Color32::from_rgb(255, 255, 100),
                            };
                            ui.colored_label(
                                color,
                                format!("[{}] {}", entry.simulation_time, entry.message),
                            );
                        }
                    });
            });

            ui.add_space(10.0);

            ui.horizontal(|ui| {
                if ui.button("Export CSV").clicked() {
                    if let Err(e) = self.simulation.logger.export_csv("logs.csv") {
                        eprintln!("Error exporting CSV: {e}");
                    }
                }
                if ui.button("Export JSON").clicked() {
                    if let Err(e) = self.simulation.logger.export_json("logs.json") {
                        eprintln!("Error exporting JSON: {e}");
                    }
                }
            });
        });
    }
}
