use gloo_storage::{LocalStorage, Storage};

use crate::ui::{App, Monitor};

const STORAGE_KEY: &str = "monitor_data";

impl App {
    pub fn load() -> gloo_storage::Result<Vec<Monitor>> {
        LocalStorage::get(STORAGE_KEY)
    }

    pub fn save(&self) {
        let monitors = match self.monitor_view.iter() {
            Some(iter) => iter.map(|(_, m)| m).collect::<Vec<_>>(),
            None => Vec::new()
        };
        gloo_storage::LocalStorage::set(STORAGE_KEY, monitors).unwrap()
    }
}