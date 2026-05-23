use eframe::{Frame, egui};

#[derive(Default)]
struct App {
    name: String,
    age: u32,
    gender: Gender,
    race: Race,
}

#[derive(Default)]
enum Gender {
    #[default]
    Male,
    Female,
    Other,
}

#[derive(Default)]
enum Race {
    #[default]
    Human,
    Alien,
}

impl App {
    fn summarize() {}
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut eframe::egui::Ui, frame: &mut eframe::Frame) {
        ui.vertical_centered_justified(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::Slider::new(&mut self.age, 0..=150)
                        .step_by(1.0)
                        .text("Age:"),
                );
                ui.add(egui::Label::new(self.age.to_string()));
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new("Your Name: "));
                ui.add(egui::TextEdit::singleline(&mut self.name).frame(
                    egui::Frame::default().stroke(egui::Stroke::new(1.0, egui::Color32::GRAY)),
                ));
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "egui-ui-demo",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(App::default()))),
    )
}
