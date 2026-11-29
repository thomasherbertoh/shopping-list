use std::num::ParseIntError;

use eframe::egui::{Color32, RichText, Ui};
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
enum ItemStatus {
    Low,
    Medium,
    High,
    Excellent,
}

impl ItemStatus {
    pub fn get_item_status_from_item(list_item: &ListItem) -> ItemStatus {
        Self::get_item_status(list_item.quantity, list_item.target_quantity)
    }

    pub fn get_item_status(quantity: usize, target_quantity: usize) -> ItemStatus {
        if target_quantity == 0 {
            return ItemStatus::Low;
        }
        let quantity_percent = quantity as f32 / target_quantity as f32;

        if quantity_percent < 0.3 {
            ItemStatus::Low
        } else if (0.3..=0.7).contains(&quantity_percent) {
            ItemStatus::Medium
        } else if quantity_percent <= 1.0 {
            ItemStatus::High
        } else {
            ItemStatus::Excellent
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct ListItem {
    name: String,
    quantity: usize,
    target_quantity: usize,
    item_status: ItemStatus,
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
        let quantity = quantity.trim().parse::<usize>()?;
        let target_quantity = target_quantity.trim().parse()?;
        Ok(Self {
            name: name.into(),
            quantity,
            target_quantity,
            item_status: ItemStatus::get_item_status(quantity, target_quantity),
        })
    }

    /// Draws the list item and returns `true` if there's a reason to persist it, false otherwise.
    pub fn draw(&mut self, ui: &mut Ui) -> bool {
        let mut persist = false;

        const TOTAL_QUANTITY_COLOUR: Color32 = Color32::from_rgb(0, 255, 0);
        ui.horizontal(|ui| {
            ui.label(self.name.clone());
            ui.label(RichText::new(format!("{}", self.quantity)).color(self.get_quantity_colour()));
            ui.label("/");
            ui.label(
                RichText::new(format!("{}", self.target_quantity)).color(TOTAL_QUANTITY_COLOUR),
            );

            if ui.button("+").clicked() {
                persist = persist || self.increment_quantity();
            }
            if ui.button("-").clicked() {
                persist = persist || self.decrement_quantity();
            }
        });

        persist
    }

    fn get_quantity_colour(&self) -> Color32 {
        const LOW_QUANTITY_COLOUR: Color32 = Color32::from_rgb(255, 0, 0);
        const MEDIUM_QUANTITY_COLOUR: Color32 = Color32::from_rgb(255, 255, 0);
        const HIGH_QUANTITY_COLOUR: Color32 = Color32::from_rgb(0, 255, 0);
        const EXCELLENT_QUANTITY_COLOUR: Color32 = Color32::from_rgb(100, 175, 200);

        match self.item_status {
            ItemStatus::Low => LOW_QUANTITY_COLOUR,
            ItemStatus::Medium => MEDIUM_QUANTITY_COLOUR,
            ItemStatus::High => HIGH_QUANTITY_COLOUR,
            ItemStatus::Excellent => EXCELLENT_QUANTITY_COLOUR,
        }
    }

    /// Increments the quantity and returns `true` to say it should be persisted.
    fn increment_quantity(&mut self) -> bool {
        self.quantity += 1;
        self.item_status = ItemStatus::get_item_status_from_item(self);
        true
    }

    /// Attempts to decrement the quantity and returns `true` if it was successful to say it should be persisted, `false` otherwise.
    fn decrement_quantity(&mut self) -> bool {
        if self.quantity > 0 {
            self.quantity -= 1;
            self.item_status = ItemStatus::get_item_status_from_item(self);
            true
        } else {
            false // nothing changed
        }
    }
}
