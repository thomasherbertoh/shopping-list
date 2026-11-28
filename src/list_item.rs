use std::num::ParseIntError;

use eframe::egui::Ui;
use serde::{Deserialize, Serialize};

pub enum ListItemError {
    ParseInt(ParseIntError),
    InvalidName(&'static str),
}

impl From<ParseIntError> for ListItemError {
    fn from(error: ParseIntError) -> Self {
        Self::ParseInt(error)
    }
}

#[derive(Deserialize, Serialize)]
pub struct ListItem {
    name: String,
    quantity: usize,
    target_quantity: usize,
}

impl ListItem {
    pub fn new(
        name: &str,
        quantity: String,
        target_quantity: String,
    ) -> Result<Self, ListItemError> {
        if name.trim().is_empty() {
            return Err(ListItemError::InvalidName("Item name cannot be empty"));
        }
        Ok(Self {
            name: name.into(),
            quantity: quantity.trim().parse::<usize>()?,
            target_quantity: target_quantity.trim().parse()?,
        })
    }

    pub fn draw(&self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.label(self.name.clone());
            ui.label(format!("{}/{}", self.quantity, self.target_quantity));
        });
    }
}
