use std::{fs::File, io::{Read, Write}};
use chrono::{Local, TimeDelta};
use crate::ui::{App, Monitor};

const LAST_HOURS: i64 = 24;

impl App {
    pub fn save(&self) {
        let mut f = File::options()
            .create(true)
            .write(true)
            .truncate(true)
            .open("data.ron")
            .unwrap();

        let day_earlier = Local::now() - TimeDelta::try_hours(LAST_HOURS).unwrap();

        let monitors = match self.monitor_view.iter() {
            Some(iter) => iter.flat_map(|(_, m)| &m.measurements)
            .filter(|m| m.dt > day_earlier)
            .collect::<Vec<_>>(),
            None => Vec::new()
        };
        let s = ron::ser::to_string_pretty(&monitors, Default::default()).unwrap();
        f.write_all(s.as_bytes()).unwrap();
    }

    pub fn load() -> std::io::Result<Vec<Monitor>> {
        let mut f = File::open("data.ron")?;
        let mut s = String::new();
        f.read_to_string(&mut s)?;
        Ok(ron::de::from_str(&s).unwrap())
    }
}