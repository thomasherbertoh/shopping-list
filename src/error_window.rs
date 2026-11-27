use eframe::egui::{Color32, RichText, Ui, Window};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct ErrorWindow {
    title: String,
    content: String,
    open: bool,
}

impl ErrorWindow {
    pub fn new(title: String, content: String) -> Self {
        Self {
            title,
            content,
            open: true,
        }
    }

    pub fn open(&mut self, ui: &mut Ui) {
        Window::new(&self.title)
            .title_bar(true)
            .open(&mut self.open)
            .show(ui, |ui| {
                ui.label(
                    RichText::new(&self.content)
                        .heading()
                        .color(Color32::from_rgb(255, 0, 0)),
                );
            });
    }

    pub fn is_open(&self) -> bool {
        self.open
    }
}
