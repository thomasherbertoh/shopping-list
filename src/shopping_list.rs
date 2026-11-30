use eframe::egui::{CentralPanel, Color32, RichText, Ui};
use serde::{Deserialize, Serialize};

use crate::{
    error_window::ErrorWindow, item_adder::ItemAdder, item_grouper::ItemGrouper,
    list_item::ListItemError,
};

#[derive(Default, Deserialize, Serialize)]
pub struct ShoppingList {
    item_adder: ItemAdder,
    item_grouper: ItemGrouper,
    pub error_windows: Vec<ErrorWindow>,
}

impl ShoppingList {
    /// Draws the shopping list and returns `true` if there's a reason to persist it, `false` otherwise.
    pub fn draw(&mut self, ui: &mut Ui) -> bool {
        let mut persist = false;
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

            self.item_adder.draw(ui);

            if self.item_adder.is_ready() {
                match self.item_adder.add() {
                    Ok(list_item) => self.item_grouper.insert(list_item),
                    Err(list_item_error) => match list_item_error {
                        ListItemError::ParseInt(parse_int_error) => {
                            self.error("Invalid Quantity".into(), parse_int_error.to_string())
                        }
                        ListItemError::InvalidName(content) => {
                            self.error("Invalid Name".into(), content.into())
                        }
                    },
                }
                persist = true;
            }

            ui.separator();

            persist = persist || self.item_grouper.draw(ui);
        });
        persist
    }

    fn error(&mut self, title: String, content: String) {
        self.error_windows.push(ErrorWindow::new(title, content));
    }
}
