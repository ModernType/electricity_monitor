use chrono::{DateTime, Local, NaiveTime};
use derive_more::Display;
use pest::Parser;
use pest_derive::Parser;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Measurement {
    pub dt: DateTime<Local>,
    // Режим роботи
    pub work_mode: WorkMode,
    // Напруга батареї
    pub battery_v: f64,
    // Вихідна напруга
    pub output_v: f64,
    // Вхідна напруга
    pub input_v: f64,
    // Струм інвертора
    pub force_a: f64,
    // Потужність
    pub power_w: f64,
    // Навантаження
    pub usage_w: f64,
    // Вихідна частота
    pub output_hz: f64,
    // Вхідна частота
    pub input_hz: f64,
}

impl Default for Measurement {
    fn default() -> Self {
        Self { dt: Local::now(), work_mode: Default::default(), battery_v: Default::default(), output_v: Default::default(), input_v: Default::default(), force_a: Default::default(), power_w: Default::default(), usage_w: Default::default(), output_hz: Default::default(), input_hz: Default::default() }
    }
}

#[repr(u8)]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Display)]
pub enum WorkMode {
    #[default]
    #[display("Промислова мережа")]
    Line = 4,
    #[display("Акумулятор")]
    Battery = 2,
}

impl TryFrom<u8> for WorkMode {
    type Error = ();

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            2 => Ok(WorkMode::Battery),
            4 => Ok(WorkMode::Line),
            _ => Err(()),
        }
    }
}

#[derive(Parser)]
#[grammar = "./data.pest"]
struct DataParser;

pub fn read_from_csv(s: &str) -> Result<Vec<Measurement>, pest::error::Error<Rule>> {
    let records = DataParser::parse(Rule::csv, s)?;

    let mut cur_data = Measurement::default();
    let mut data = Vec::new();
    let mut written = 0;

    for record in records.into_iter().skip(1) {
        let mut iter = record.into_inner();
        let (time, parameter, value) = (iter.next().unwrap(), iter.next().unwrap(), iter.next().unwrap());
        match parameter.as_str() {
            "Режим роботи (4=line, 2=battery)" => cur_data.work_mode = WorkMode::try_from(value.as_str().parse::<u8>().unwrap()).unwrap(),
            "Напруга батареї (V)" => cur_data.battery_v = value.as_str().parse().unwrap(),
            "Вихідна напруга AC (V)" => cur_data.output_v = value.as_str().parse().unwrap(),
            "Вхідна напруга AC (V)" => cur_data.input_v = value.as_str().parse().unwrap(),
            "Струм інвертора (A)" => cur_data.force_a = value.as_str().parse().unwrap(),
            "Потужність (W)" => cur_data.power_w = value.as_str().parse().unwrap(),
            "Навантаження (W)" => cur_data.usage_w = value.as_str().parse().unwrap(),
            "Вихідна частота (Hz)" => cur_data.output_hz = value.as_str().parse().unwrap(),
            "Вхідна частота (Hz)" => cur_data.input_hz = value.as_str().parse().unwrap(),
            _ => continue,
        }
        written += 1;
        if written >= 9 {
            let time = NaiveTime::parse_from_str(time.as_str(), "%H:%M:%S").unwrap();
            cur_data.dt = cur_data.dt.with_time(time).unwrap();
            data.push(std::mem::take(&mut cur_data));
            written = 0;
        }
    }

    Ok(data)
}

#[cfg(test)]
mod test {
    use chrono::{Local, NaiveTime};

    #[test]
    fn try_load() {
        const TEST_STRING: &str = "Time,Parameter,Value
15:54:43,Режим роботи (4=line, 2=battery),2
15:54:43,Джерело живлення (2=мережа, 1=АКБ),1
15:54:43,Напруга батареї (V),26.3
15:54:43,Вихідна напруга AC (V),230
15:54:43,Вхідна напруга AC (V),0
15:54:43,Струм інвертора (A),0
15:54:43,Потужність (W),0
15:54:43,Навантаження (W),0
15:54:43,Вихідна частота (Hz),50
15:54:43,Вхідна частота (Hz),0
15:56:07,Режим роботи (4=line, 2=battery),2
15:56:07,Джерело живлення (2=мережа, 1=АКБ),1
15:56:07,Напруга батареї (V),26.3
15:56:07,Вихідна напруга AC (V),229.9
15:56:07,Вхідна напруга AC (V),0
15:56:07,Струм інвертора (A),0
15:56:07,Потужність (W),0
15:56:07,Навантаження (W),0
15:56:07,Вихідна частота (Hz),50
15:56:07,Вхідна частота (Hz),0";

        let res = super::read_from_csv(TEST_STRING).unwrap();
        let today = Local::now();
        let t1 = today.with_time(NaiveTime::from_hms_opt(15, 54, 43).unwrap()).unwrap();
        let t2 = today.with_time(NaiveTime::from_hms_opt(15, 56, 7).unwrap()).unwrap();

        assert_eq!(res, vec![
            super::Measurement {
                dt: t1,
                work_mode:crate::data::WorkMode::Battery,
                battery_v: 26.3,
                output_v: 230.,
                input_v: 0.,
                force_a: 0.,
                power_w: 0.,
                usage_w: 0.,
                output_hz: 50.,
                input_hz: 0.
            },
            super::Measurement {
                dt: t2,
                work_mode:crate::data::WorkMode::Battery,
                battery_v: 26.3,
                output_v: 229.9,
                input_v: 0.,
                force_a: 0.,
                power_w: 0.,
                usage_w: 0.,
                output_hz: 50.,
                input_hz: 0.
            },
        ]);
    }
}
