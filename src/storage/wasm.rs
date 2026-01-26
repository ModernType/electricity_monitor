use gloo_storage::{LocalStorage, Storage};
use chrono::{Local, TimeDelta};
use crate::ui::{App, Monitor};

const LAST_HOURS: i64 = 24;
const STORAGE_KEY: &str = "monitor_data";

impl App {
    pub fn load() -> gloo_storage::Result<Vec<Monitor>> {
        LocalStorage::get(STORAGE_KEY)
    }

    pub fn save(&self) {
        let day_earlier = Local::now() - TimeDelta::try_hours(LAST_HOURS).unwrap();

        let monitors = match self.monitor_view.iter() {
            Some(iter) => iter.flat_map(|(_, m)| &m.measurements)
            .filter(|m| m.dt > day_earlier)
            .collect::<Vec<_>>(),
            None => Vec::new()
        };
        gloo_storage::LocalStorage::set(STORAGE_KEY, monitors).unwrap()
    }
}