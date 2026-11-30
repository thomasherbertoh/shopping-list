use core::time::Duration;
use std::{fs, path::PathBuf};

use android_activity::AndroidApp;
use android_logger::Config;
use eframe::{APP_KEY, App, Frame, NativeOptions, Result, Storage, egui::Ui};
use log::LevelFilter;
use serde::{Deserialize, Serialize};

use crate::shopping_list::ShoppingList;

mod error_window;
mod item_adder;
mod item_grouper;
mod item_status;
mod list_item;
mod shopping_list;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) -> Result {
    android_logger::init_once(Config::default().with_max_level(LevelFilter::Info));

    let save_path = app
        .internal_data_path()
        .map(|dir| dir.join("shopping_list.json"));

    eframe::run_native(
        "Shopping List",
        NativeOptions {
            android_app: Some(app),
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(ShoppingListApp::new(save_path)))),
    )
}

#[derive(Default, Deserialize, Serialize)]
pub struct ShoppingListApp {
    shopping_list: ShoppingList,
    #[serde(skip)]
    save_path: Option<PathBuf>,
}

impl ShoppingListApp {
    pub fn new(save_path: Option<PathBuf>) -> Self {
        let mut app = save_path
            .as_ref()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|json| serde_json::from_str::<Self>(&json).ok())
            .unwrap_or_default();

        app.save_path = save_path;
        app
    }

    pub fn persist(&self) {
        if let Some(path) = &self.save_path
            && let Ok(json) = serde_json::to_string_pretty(self)
            && let Err(err) = fs::write(path, json)
        {
            log::error!("Failed to save shopping list to {:?}: {err}", path);
        };
    }
}

impl App for ShoppingListApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        let persist = ShoppingList::draw(&mut self.shopping_list, ui);

        self.shopping_list.error_windows.retain_mut(|error_window| {
            error_window.open(ui);
            error_window.is_open()
        });

        if persist {
            self.persist();
        }
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        eframe::set_value(storage, APP_KEY, self);
    }

    fn auto_save_interval(&self) -> Duration {
        Duration::from_secs(5)
    }
}
