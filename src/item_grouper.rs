use std::collections::HashMap;

use eframe::egui::Ui;
use serde::{Deserialize, Serialize};

use crate::{item_status::ItemStatus, list_item::ListItem};

#[derive(Default, Deserialize, Serialize)]
pub struct ItemGrouper {
    grouped: HashMap<ItemStatus, Vec<ListItem>>,
}

impl ItemGrouper {
    pub fn insert(&mut self, list_item: ListItem) {
        self.grouped
            .entry(ItemStatus::get_item_status_from_item(&list_item))
            .or_default()
            .push(list_item);
    }

    pub fn items_for_mut(&mut self, item_status: &ItemStatus) -> &mut [ListItem] {
        self.grouped
            .get_mut(item_status)
            .map(|v| v.as_mut_slice())
            .unwrap_or(&mut [])
    }

    fn move_item(&mut self, from: &ItemStatus, to: ItemStatus, item_name: &str) {
        if *from == to {
            return;
        }

        let Some(source_vec) = self.grouped.get_mut(from) else {
            return;
        };

        // Get the position in the old vector
        if let Some(pos) = source_vec
            .iter()
            .position(|list_item| list_item.name == item_name)
        {
            let item = source_vec.remove(pos);

            self.grouped.entry(to).or_default().push(item);
        }
    }

    fn remove_item(&mut self, item_status: &ItemStatus, item_name: &str) {
        // Find the vector that corresponds to the given `item_status`
        let Some(items) = self.grouped.get_mut(item_status) else {
            return;
        };

        // Find the location in the vector
        let Some(pos) = items
            .iter()
            .position(|list_item| list_item.name == item_name)
        else {
            return;
        };

        // Remove the item
        items.remove(pos);
    }

    fn update_statuses(&mut self) {
        let mut moves = Vec::new();

        for item_status in ItemStatus::iter() {
            let status = item_status;
            let items = self.items_for_mut(status);

            for item in items.iter_mut() {
                let new_item_status = ItemStatus::get_item_status_from_item(item);
                if *item_status != new_item_status {
                    moves.push((item_status, new_item_status, item.name.clone()));
                }
            }
        }

        for (from, to, name) in moves {
            self.move_item(from, to, &name);
        }
    }

    fn drop_droppables(&mut self) {
        let mut to_remove = Vec::new();
        for item_status in ItemStatus::iter() {
            let status = item_status;
            let items = self.items_for_mut(status);

            for item in items.iter_mut() {
                if item.is_droppable() {
                    to_remove.push((item_status, item.name.clone()));
                }
            }
        }

        for (item_status, item_name) in to_remove {
            self.remove_item(item_status, &item_name);
        }
    }

    /// Draws the item grouper and returns `true` if there's a reason to persist it, `false` otherwise
    pub fn draw(&mut self, ui: &mut Ui) -> bool {
        let mut persist = false;

        for item_status in ItemStatus::iter() {
            let items = self.items_for_mut(item_status);
            if !items.is_empty() {
                item_status.draw(ui, items.len());

                ui.separator();

                items.sort();
                for item in items.iter_mut() {
                    persist = persist || item.draw(ui);
                }

                ui.separator();
            }
        }

        self.update_statuses();

        self.drop_droppables();

        persist
    }
}
