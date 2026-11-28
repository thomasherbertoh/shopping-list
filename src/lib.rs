use android_activity::AndroidApp;
use android_logger::Config;
use eframe::{APP_KEY, App, Frame, NativeOptions, Result, Storage, egui::Ui};
use log::LevelFilter;
use serde::{Deserialize, Serialize};

use crate::shopping_list::ShoppingList;

mod adder;
mod error_window;
mod list_item;
mod shopping_list;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) -> Result {
    android_logger::init_once(Config::default().with_max_level(LevelFilter::Info));
    eframe::run_native(
        "Shopping List",
        NativeOptions {
            android_app: Some(app),
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(ShoppingListApp::new()))),
    )
}

#[derive(Default, Deserialize, Serialize)]
pub struct ShoppingListApp {
    shopping_list: ShoppingList,
}

impl ShoppingListApp {
    pub fn new() -> Self {
        Self {
            shopping_list: ShoppingList::new(Vec::new(), String::new()),
        }
    }
}

impl App for ShoppingListApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut Frame) {
        ShoppingList::draw(&mut self.shopping_list, ui);

        self.shopping_list.error_windows.retain_mut(|error_window| {
            error_window.open(ui);
            error_window.is_open()
        });
    }

    fn save(&mut self, storage: &mut dyn Storage) {
        eframe::set_value(storage, APP_KEY, self);
    }
}
