use chrono::{DateTime, Local};
use derive_more::Display;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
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

impl PartialEq for Measurement {
    fn eq(&self, other: &Self) -> bool {
        self.work_mode == other.work_mode &&
        self.battery_v == other.battery_v &&
        self.output_v == other.output_v &&
        self.input_v == other.input_v &&
        self.force_a == other.force_a &&
        self.power_w == other.power_w &&
        self.usage_w == other.usage_w &&
        self.output_hz == other.output_hz &&
        self.input_hz == other.input_hz
    }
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

impl TryFrom<f64> for WorkMode {
    type Error = ();

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::try_from(value as u8)
    }
}

#[derive(Deserialize)]
struct JsonResponse {
    #[serde(rename = "status")]
    _status: String,
    message: Vec<JsonKeyValueMain>
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct JsonKeyValueMain {
    key: u64,
    value: Vec<DataKeyValue>
}

#[derive(Deserialize)]
struct DataKeyValue {
    #[serde(rename = "Key")]
    parameter: String,
    #[serde(rename = "Value")]
    value: f64,
}

pub fn read_response(s: &str) -> Option<Measurement> {
    let mut measurement = Measurement::default();

    let response: JsonResponse = serde_json::from_str(s).inspect_err(|e| println!("Error parsing {s}: {e}")).unwrap();
    response.message.into_iter()
    .filter_map(|v| (v.key == 5).then(|| v.value))
    .flatten()
    .for_each(|data| {
        match data.parameter.as_str() {
            "Режим роботи (4=line, 2=battery)" => measurement.work_mode = WorkMode::try_from(data.value).unwrap_or_default(),
            "Напруга батареї (V)" => measurement.battery_v = data.value,
            "Вихідна напруга AC (V)" => measurement.output_v = data.value,
            "Вхідна напруга AC (V)" => measurement.input_v = data.value,
            "Струм інвертора (A)" => measurement.force_a = data.value,
            "Потужність (W)" => measurement.power_w = data.value,
            "Навантаження (W)" => measurement.usage_w = data.value,
            "Вихідна частота (Hz)" => measurement.output_hz = data.value,
            "Вхідна частота (Hz)" => measurement.input_hz = data.value,
            _ => (),
        }
    });

    if measurement == Measurement::default() {
        println!("Received empty measurement from response: {s}");
        None
    }
    else {
        Some(measurement)
    }
}
