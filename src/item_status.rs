use std::slice::Iter;

use eframe::egui::{Color32, RichText, Ui};
use serde::{Deserialize, Serialize};

use crate::list_item::ListItem;

#[derive(Clone, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum ItemStatus {
    Low,
    Medium,
    High,
    Excellent,
}

impl ItemStatus {
    const LOW_QUANTITY_COLOUR: Color32 = Color32::from_rgb(255, 0, 0);
    const MEDIUM_QUANTITY_COLOUR: Color32 = Color32::from_rgb(255, 255, 0);
    const HIGH_QUANTITY_COLOUR: Color32 = Color32::from_rgb(0, 255, 0);
    const EXCELLENT_QUANTITY_COLOUR: Color32 = Color32::from_rgb(100, 175, 200);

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
    pub fn get_status_colour_for_item(list_item: &ListItem) -> Color32 {
        Self::get_colour_for_status(&Self::get_item_status_from_item(list_item))
    }

    pub fn get_colour_for_status(item_status: &ItemStatus) -> Color32 {
        match item_status {
            ItemStatus::Low => Self::LOW_QUANTITY_COLOUR,
            ItemStatus::Medium => Self::MEDIUM_QUANTITY_COLOUR,
            ItemStatus::High => Self::HIGH_QUANTITY_COLOUR,
            ItemStatus::Excellent => Self::EXCELLENT_QUANTITY_COLOUR,
        }
    }

    pub fn get_name_for_status(item_status: &ItemStatus) -> String {
        match item_status {
            ItemStatus::Low => "Low".into(),
            ItemStatus::Medium => "Medium".into(),
            ItemStatus::High => "High".into(),
            ItemStatus::Excellent => "Excellent".into(),
        }
    }

    pub const ALL: [Self; 4] = [Self::Low, Self::Medium, Self::High, Self::Excellent];

    pub fn iter() -> Iter<'static, Self> {
        Self::ALL.iter()
    }

    pub fn draw(&self, ui: &mut Ui, num: usize) {
        ui.label(
            RichText::new(format!("{} ({})", Self::get_name_for_status(self), num))
                .heading()
                .color(Self::get_colour_for_status(self)),
        );
    }
}
