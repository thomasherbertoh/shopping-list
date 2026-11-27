use eframe::egui::Ui;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct ListItem {
    name: String,
    quantity: usize,
    max_quantity: usize,
}

impl ListItem {
    pub fn new(name: &str, quantity: usize, max_quantity: usize) -> Option<Self> {
        if name.trim().is_empty() {
            return None;
        }
        Some(Self {
            name: name.into(),
            quantity,
            max_quantity,
        })
    }

    pub fn add(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(self.name.clone());
            ui.label(format!("{}/{}", self.quantity, self.max_quantity));
        });
    }
}
