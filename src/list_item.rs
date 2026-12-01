use core::cmp::Ordering;
use std::num::ParseIntError;

use eframe::egui::{Align, Button, Color32, Frame, Layout, RichText, Ui};
use serde::{Deserialize, Serialize};

use crate::item_status::ItemStatus;

pub enum ListItemError {
    ParseInt(ParseIntError),
    InvalidName(&'static str),
}

impl From<ParseIntError> for ListItemError {
    fn from(error: ParseIntError) -> Self {
        Self::ParseInt(error)
    }
}

#[derive(Deserialize, Eq, PartialEq, Serialize)]
pub struct ListItem {
    pub name: String,
    pub quantity: usize,
    pub target_quantity: usize,
    /// Set to `true` when we want to remove the item from the list
    to_drop: bool,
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
            to_drop: false,
        })
    }

    /// Draws the list item and returns `true` if there's a reason to persist it, false otherwise.
    pub fn draw(&mut self, ui: &mut Ui, ind: usize) -> bool {
        let mut persist = false;

        const TOTAL_QUANTITY_COLOUR: Color32 = Color32::from_rgb(0, 255, 0);

        let base = ui.visuals().panel_fill;
        let slightly_lighter = base.lerp_to_gamma(Color32::WHITE, 0.12);

        // Every other item has a slightly lighter background colour to help distinguish the rows
        Frame::new()
            .fill(if ind.is_multiple_of(2) {
                base
            } else {
                slightly_lighter
            })
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(self.name.clone());
                    ui.label(
                        RichText::new(format!("{}", self.quantity))
                            .color(ItemStatus::get_status_colour_for_item(self)),
                    );
                    ui.label("/");
                    ui.label(
                        RichText::new(format!("{}", self.target_quantity))
                            .color(TOTAL_QUANTITY_COLOUR),
                    );

                    if ui.button("+").clicked() {
                        persist = persist || self.increment_quantity();
                    }
                    if ui.button("-").clicked() {
                        persist = persist || self.decrement_quantity();
                    }

                    // Align the delete button to the right
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let remove_button =
                            Button::new(RichText::new("x").color(Color32::from_rgb(255, 0, 0)));
                        if ui.add(remove_button).clicked() {
                            persist = persist || self.drop_item();
                        }
                    });
                });
            });

        persist
    }

    /// Increments the quantity and returns `true` to say it should be persisted.
    fn increment_quantity(&mut self) -> bool {
        self.quantity += 1;

        true
    }

    /// Attempts to decrement the quantity and returns `true` if it was successful to say it should be persisted, `false` otherwise.
    fn decrement_quantity(&mut self) -> bool {
        if self.quantity > 0 {
            self.quantity -= 1;

            true
        } else {
            false // nothing changed
        }
    }

    // Marks the current item to be dropped and returns `true` to say it should be persisted.
    fn drop_item(&mut self) -> bool {
        self.to_drop = true;
        true
    }

    pub fn is_droppable(&self) -> bool {
        self.to_drop
    }
}

impl Ord for ListItem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.name.cmp(&other.name)
    }
}

impl PartialOrd for ListItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
