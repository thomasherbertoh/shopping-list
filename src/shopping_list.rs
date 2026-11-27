use eframe::{
    Frame,
    egui::{CentralPanel, Color32, RichText, Ui},
};
use serde::{Deserialize, Serialize};

use crate::{error_window::ErrorWindow, list_item::ListItem};

#[derive(Default, Deserialize, Serialize)]
pub struct ShoppingList {
    items: Vec<ListItem>,
    input: String,
    pub error_windows: Vec<ErrorWindow>,
}

impl ShoppingList {
    pub fn new(items: Vec<ListItem>, input: String) -> Self {
        Self {
            items,
            input,
            error_windows: Vec::new(),
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        CentralPanel::default().show(ui, |ui| {
            ui.set_pixels_per_point(3.0);

            // avoid notch area
            let screen_height = ui.input(|input_state| input_state.viewport_rect().height());
            let top_buffer = (screen_height * 0.05).max(28.0);
            ui.add_space(top_buffer);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Shopping List")
                        .heading()
                        .color(Color32::from_rgb(100, 175, 200)),
                );
            });

            ui.separator();

            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.input);
                if ui.button("Add").clicked() {
                    match ListItem::new(&self.input, 1, 3) {
                        Some(list_item) => self.items.push(list_item),
                        None => {
                            self.error("Error".into(),
                                format!(
                                    "There was an error while creating the item with name `{}`. Did you remember to insert a name?",
                                    self.input
                                ));
                        }
                    }
                    self.input.clear();
                }
            });

            ui.separator();

            for item in &self.items {
                item.add(ui);
            }
        });
    }

    fn error(&mut self, title: String, content: String) {
        self.error_windows.push(ErrorWindow::new(title, content));
    }
}
