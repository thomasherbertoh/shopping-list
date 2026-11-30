use eframe::egui::{TextEdit, Ui};
use serde::{Deserialize, Serialize};

use crate::list_item::{ListItem, ListItemError};

#[derive(Deserialize, Serialize)]
pub struct ItemAdder {
    item_name: String,
    quantity: String,
    target_quantity: String,
    /// Set to `true` when we have an item to add
    ready: bool,
}

impl Default for ItemAdder {
    fn default() -> Self {
        Self {
            item_name: "".into(),
            quantity: "".into(),
            target_quantity: "".into(),
            ready: false,
        }
    }
}

impl ItemAdder {
    pub fn draw(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label("Item name:");
            ui.add(TextEdit::singleline(&mut self.item_name).desired_width(140.0));
        });

        ui.horizontal(|ui| {
            ui.label("Current quantity/target quantity:");
            ui.add(TextEdit::singleline(&mut self.quantity).desired_width(50.0));
            ui.label("/");
            ui.add(TextEdit::singleline(&mut self.target_quantity).desired_width(50.0));
        });

        if ui.button("Add").clicked() {
            self.ready = true;
        }
    }

    pub fn add(&mut self) -> Result<ListItem, ListItemError> {
        let new_item = ListItem::new(
            &self.item_name,
            self.quantity.clone(),
            self.target_quantity.clone(),
        )?;

        *self = Self::default();
        Ok(new_item)
    }

    pub fn is_ready(&self) -> bool {
        self.ready
    }
}
