use eframe::egui::{CentralPanel, Color32, RichText, Ui};
use serde::{Deserialize, Serialize};

use crate::{
    adder::Adder,
    error_window::ErrorWindow,
    list_item::{ListItem, ListItemError},
};

#[derive(Default, Deserialize, Serialize)]
pub struct ShoppingList {
    adder: Adder,
    items: Vec<ListItem>,
    input: String,
    pub error_windows: Vec<ErrorWindow>,
}

impl ShoppingList {
    pub fn new(items: Vec<ListItem>, input: String) -> Self {
        Self {
            adder: Adder::new(),
            items,
            input,
            error_windows: Vec::new(),
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        CentralPanel::default().show(ui, |ui: &mut Ui| {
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

            self.adder.draw(ui);

            if self.adder.is_ready() {
                match self.adder.add() {
                    Ok(list_item) => self.items.push(list_item),
                    Err(list_item_error) => match list_item_error {
                        ListItemError::ParseInt(parse_int_error) => {
                            self.error("Invalid Quantity".into(), parse_int_error.to_string())
                        }
                        ListItemError::InvalidName(content) => {
                            self.error("Invalid Name".into(), content.into())
                        }
                    },
                }
            }

            ui.separator();

            for item in &mut self.items {
                item.draw(ui);
            }
        });
    }

    fn error(&mut self, title: String, content: String) {
        self.error_windows.push(ErrorWindow::new(title, content));
    }
}
