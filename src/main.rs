use eframe::egui;

mod exercises;

use exercises::*;

struct BootcampApp {
    current_tab: usize,
    ex03: ex03_state::Ex03State,
    ex04: ex04_interaction::Ex04State,
    ex05: ex05_animation::Ex05State,
    ex06: ex06_overlay::Ex06State,
}

impl Default for BootcampApp {
    fn default() -> Self {
        Self {
            current_tab: 0,
            ex03: Default::default(),
            ex04: Default::default(),
            ex05: Default::default(),
            ex06: Default::default(),
        }
    }
}

const TABS: &[&str] = &[
    "01 Shapes",
    "02 Layout",
    "03 State",
    "04 Interaction",
    "05 Animation",
    "06 Overlay",
];

impl eframe::App for BootcampApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("egui bootcamp");
                ui.separator();
                for (i, tab) in TABS.iter().enumerate() {
                    if ui.selectable_label(self.current_tab == i, *tab).clicked() {
                        self.current_tab = i;
                    }
                }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                match self.current_tab {
                    0 => ex01_shapes::all(ui),
                    1 => ex02_layout::all(ui),
                    2 => ex03_state::all(ui, &mut self.ex03),
                    3 => ex04_interaction::all(ui, &mut self.ex04),
                    4 => ex05_animation::all(ui, &mut self.ex05),
                    5 => ex06_overlay::all(ui, &mut self.ex06),
                    _ => {}
                }
            });
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 700.0])
            .with_min_inner_size([400.0, 300.0]),
        ..Default::default()
    };
    eframe::run_native(
        "egui Bootcamp",
        options,
        Box::new(|_cc| Ok(Box::new(BootcampApp::default()))),
    )
}
