use android_activity::AndroidApp;
use android_logger::Config;
use eframe::{
    APP_KEY, App, Frame, NativeOptions, Result, Storage,
    egui::{CentralPanel, Ui},
};
use log::LevelFilter;
use serde::{Deserialize, Serialize};

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) -> Result {
    android_logger::init_once(Config::default().with_max_level(LevelFilter::Info));
    let options = NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    eframe::run_native(
        "Shopping List",
        options,
        Box::new(|_| Ok(Box::new(ShoppingListApp::default()))),
    )
}

#[derive(Default, Deserialize, Serialize)]
struct ShoppingListApp {
    items: Vec<String>,
    input: String,
}

impl App for ShoppingListApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            let screen_height = ui.input(|input_state| input_state.viewport_rect().height());
            let top_buffer = (screen_height * 0.05).max(28.0);
            ui.add_space(top_buffer);
            ui.heading("Shopping List");

            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.input);
                if ui.button("Add").clicked() && !self.input.trim().is_empty() {
                    self.items.push(self.input.trim().to_owned());
                    self.input.clear();
                }
            });

            ui.separator();

            for item in &self.items {
                ui.label(item);
            }
        });
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        eframe::set_value(storage, APP_KEY, self);
    }

    fn persist_egui_memory(&self) -> bool {
        true
    }
}
