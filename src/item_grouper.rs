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

    /// Takes a predicate according to which we should apply the given `Apply` to an item
    fn apply_per_item<T, Pred, Apply>(&mut self, mut predicate: Pred, mut apply: Apply)
    where
        Pred: FnMut(ItemStatus, &mut ListItem) -> Option<T>,
        Apply: FnMut(&mut Self, T),
    {
        let mut actions = Vec::new();

        for item_status in ItemStatus::iter() {
            let status = item_status;
            let items = self.items_for_mut(status);

            for item in items.iter_mut() {
                if let Some(action) = predicate(status.clone(), item) {
                    actions.push(action);
                }
            }
        }

        for action in actions {
            apply(self, action);
        }
    }

    fn update_statuses(&mut self) {
        self.apply_per_item(
            |item_status, item| {
                let new_status = ItemStatus::get_item_status_from_item(item);
                (item_status != new_status).then_some((item_status, new_status, item.name.clone()))
            },
            |grouper, (from, to, name)| {
                grouper.move_item(&from, to, &name);
            },
        );
    }

    fn drop_droppables(&mut self) {
        self.apply_per_item(
            |item_status, item| {
                item.is_droppable()
                    .then_some((item_status, item.name.clone()))
            },
            |grouper, (item_status, name)| grouper.remove_item(&item_status, &name),
        );
    }

    /// Functions to be run after the draw loop for the grouper
    fn after_draw(&mut self) {
        self.update_statuses();
        self.drop_droppables();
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
                for (i, item) in items.iter_mut().enumerate() {
                    persist = persist || item.draw(ui, i);
                }

                ui.separator();
            }
        }

        self.after_draw();

        persist
    }
}
