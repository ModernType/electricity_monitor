use std::{collections::VecDeque, fmt::Debug, net::{Ipv4Addr, SocketAddrV4}, sync::LazyLock};
use chrono::{DateTime, Local, TimeDelta};
use iced::{Alignment, Border, Color, Element, Length, Padding, Task, widget::{Column, Row, Stack, button, container, mouse_area, pane_grid, text}};
use iced_plot::{PlotUiMessage, PlotWidget, PlotWidgetBuilder, Series};
use serde::{Deserialize, Serialize};
use crate::{data::Measurement, icon, ui::ext::PushMaybe};

use super::Message as MainMessage;

const LAST_HOURS: i64 = 1;
const LOW_BATTERY: f64 = 24.0;
const LOW_INPUT_V: f64 = 150.0;

static PLOT_TIME_START: LazyLock<DateTime<Local>> = LazyLock::new(|| Local::now());


#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant, clippy::enum_variant_names)]
pub enum Message {
    AddMonitor(Monitor),
    DeleteMonitor(SocketAddrV4),
    Dragged(pane_grid::DragEvent),
    Resize(pane_grid::ResizeEvent),
    Maximize(pane_grid::Pane),
    UpdatePlot(pane_grid::Pane, Measurement),
    PlotMessage(pane_grid::Pane, PlotUiMessage),
    Toggle(pane_grid::Pane, bool),
    ToggleIpVisible(SocketAddrV4, bool),
    ShowMeasurement(pane_grid::Pane, bool),
    LockedChanged(pane_grid::Pane, bool),
}

impl From<Message> for MainMessage {
    fn from(value: Message) -> Self {
        Self::MonitorsMessage(value)
    }
}

#[derive(Debug, Clone)]
pub struct MonitorLayout {
    pub monitors: Option<pane_grid::State<Monitor>>,
    pub hidden: Vec<(pane_grid::Pane, Monitor)>,
}

impl MonitorLayout {
    pub fn new(mut monitors: Vec<Monitor>) -> Self {
        let iter = monitors.iter();
        let ((mut state, mut last_pane), p) = match iter.filter(|m| !m.hidden).enumerate().next() {
            Some((p, monitor)) => (pane_grid::State::new(monitor.clone()), p),
            None => {
                return Self {
                    monitors: None,
                    hidden: Vec::new(),
                }
            }
        };

        monitors.swap_remove(p);
        let mut hidden = Vec::new();

        for m in monitors {
            if m.hidden {
                hidden.push((last_pane, m));
            }
            else {
                let (pane, _) = state.split(pane_grid::Axis::Horizontal, last_pane, m).unwrap();
                last_pane = pane;
            }
        }

        Self {
            monitors: Some(state),
            hidden,
        }
    }

    pub fn update(&mut self, message: Message) -> Task<MainMessage> {
        match message {
            Message::AddMonitor(monitor) => {
                match self.monitors.as_mut() {
                    Some(monitors) => {
                        let first = monitors.iter().map(|(p, _)| *p).next().unwrap();
                        let _ = monitors.split(pane_grid::Axis::Horizontal, first, monitor).unwrap();
                    },
                    None => {
                        let (state, _pane) = pane_grid::State::new(monitor);
                        self.monitors = Some(state);
                    }
                }
            },
            Message::DeleteMonitor(addr) => {
                let mut iter = self.monitors.as_mut().unwrap().iter_mut();
                let res = iter.find(|(_, m)| m.ip == addr).map(|(p, _)| *p);
                drop(iter);
                if let Some(pane) = res {
                    self.monitors.as_mut().unwrap().close(pane);
                }
                else {
                    let i = self.hidden.iter().position(|v| v.1.ip == addr);
                    if let Some(i) = i {
                        self.hidden.swap_remove(i);
                    }
                }
            },
            Message::Dragged(drag_event) => {
                if let pane_grid::DragEvent::Dropped { pane, target } = drag_event {
                    let state = self.monitors.as_mut().unwrap();
                    state.drop(pane, target);
                }
            },
            Message::Resize(resize_event) => {
                let state = self.monitors.as_mut().unwrap();
                state.resize(resize_event.split, resize_event.ratio);
            },
            Message::Maximize(pane) => {
                let state = self.monitors.as_mut().unwrap();
                if state.maximized().is_none() {
                    state.maximize(pane);
                }
                else {
                    state.restore();
                }
            },
            Message::UpdatePlot(pane, measurement) => {
                let mut maybe_tasks = Vec::with_capacity(2);
                if let Some(mon) = self.monitors.as_mut().unwrap().get_mut(pane) {
                    if !mon.low_battery_alerted && measurement.battery_v <= LOW_BATTERY {
                        mon.low_battery_alerted = true;
                        maybe_tasks.push(Task::perform(
                            rfd::AsyncMessageDialog::new()
                            .set_title("Низький заряд акумулятора")
                            .set_description(format!("Монітор {} показує низьку напругу на акумуляторі!", &mon.name))
                            .set_buttons(rfd::MessageButtons::Ok)
                            .show(),
                            |_| MainMessage::Animate
                        ));
                    }
                    else if measurement.battery_v > LOW_BATTERY {
                        mon.low_battery_alerted = false;
                    }

                    if !mon.low_input_v_alerted && measurement.input_v <= LOW_INPUT_V {
                        mon.low_input_v_alerted = true;
                        maybe_tasks.push(Task::perform(
                            rfd::AsyncMessageDialog::new()
                            .set_title("Низька вхідна напруга")
                            .set_description(format!("Монітор {} показує низьку напругу на вході! Ймовірно зникло промислове живлення", &mon.name))
                            .set_buttons(rfd::MessageButtons::Ok)
                            .show(),
                            |_| MainMessage::Animate
                        ));
                    }
                    else if measurement.input_v > LOW_INPUT_V {
                        mon.low_input_v_alerted = false;
                    }

                    mon.update_measurements(measurement);
                    return Task::batch(maybe_tasks)
                }
            },
            Message::PlotMessage(pane, plot_msg) => {
                let state = self.monitors.as_mut().unwrap();
                state.get_mut(pane).unwrap().update(Some(plot_msg));
            },
            Message::Toggle(pane, hidden) => {
                if !hidden && self.monitors.as_mut().unwrap().len() == 1 {
                    return Task::none();
                }
                if !hidden && let Some((mut monitor, neighbor)) = self.monitors.as_mut().unwrap().close(pane) {
                    monitor.hidden = true;
                    self.hidden.push((neighbor, monitor));
                }
                else if let Some(i) = self.hidden.iter().position(|(p, _)| *p == pane) {
                    let (pane, mut monitor) = self.hidden.swap_remove(i);
                    monitor.hidden = false;
                    if self.exists(pane) {
                        self.monitors.as_mut().unwrap().split(pane_grid::Axis::Horizontal, pane, monitor).unwrap();
                    }
                    else {
                        let first = self.monitors.as_ref().unwrap().iter().map(|(p, _)| *p).next().unwrap();
                        self.monitors.as_mut().unwrap().split(pane_grid::Axis::Horizontal, first, monitor);
                    }
                }
                return Task::done(MainMessage::Save);
            },
            Message::ToggleIpVisible(name, state) => {
                if let Some((_, m)) = self.monitors.as_mut().unwrap().iter_mut().find(|(_, m)| m.ip == name) {
                    m.show_ip = state;
                }
                else if let Some(m) = self.get_mut_hidden(name) {
                    m.show_ip = state;
                }
            },
            Message::ShowMeasurement(pane, state) => {
                let monitor = self.monitors.as_mut().unwrap().get_mut(pane).unwrap();
                monitor.show_last_measurement = state;
            },
            Message::LockedChanged(pane, state) => {
                let monitor = self.monitors.as_mut().unwrap().get_mut(pane).unwrap();
                monitor.locked = state;
                monitor.plot.autoscale_on_updates(state);
            },
        }

        Task::none()
    }

    pub fn find(&mut self, addr: SocketAddrV4) -> Option<&mut Monitor> {
        self.iter_mut()?.find(|(_, m)| m.ip == addr).map(|(_, m)| m)
    }

    pub fn get_mut_hidden(&mut self, addr: SocketAddrV4) -> Option<&mut Monitor> {
        let i = self.hidden.iter().position(|(_, m)| m.ip == addr)?;
        self.hidden.get_mut(i).map(|(_, m)| m)
    }

    pub fn exists(&self, pane: pane_grid::Pane) -> bool {
        match self.monitors.as_ref() {
            None => false,
            Some(monitors) => {
                monitors.iter().any(|(p, _)| *p == pane)
            },
        }
    }

    pub fn iter(&self) -> Option<impl Iterator<Item = (&pane_grid::Pane, &Monitor)>> {
        Some(
            self.monitors.as_ref()?.iter()
            .chain(
                self.hidden.iter().map(|(p, m)| (p, m))
            )
        )
    }

    pub fn iter_mut(&mut self) -> Option<impl Iterator<Item = (&pane_grid::Pane, &mut Monitor)>> {
        Some(
            self.monitors.as_mut()?.iter_mut()
            .chain(
                self.hidden.iter_mut().map(|(p, m)| (&*p, m))
            )
        )
    }

    pub fn view(&self) -> Element<'_, Message> {
        if let Some(monitors) = &self.monitors {
            pane_grid(monitors, |pane, monitor, is_maximised| {
                let show_measurement = monitor.show_last_measurement;
                let locked = monitor.locked;
                pane_grid::Content::new(monitor.view(pane, is_maximised))
                .title_bar(
                    pane_grid::TitleBar::new(
                        container(
                            Row::new()
                            .align_y(Alignment::Center)
                            .spacing(10)
                            .push(
                                text(&monitor.name)
                            )
                            .push(
                                button(icon!(list_alt))
                                .style(button::subtle)
                                .on_press(Message::ShowMeasurement(pane, !show_measurement))
                            )
                            .push(
                                button(
                                    if locked {
                                        icon!(lock)
                                    }
                                    else {
                                        icon!(lock_open)
                                    }
                                )
                                .style(button::subtle)
                                .on_press(Message::LockedChanged(pane, !locked))
                            )
                        )
                        .padding(Padding::default().horizontal(10).vertical(3))
                    )
                    .style(|theme: &iced::Theme| {
                        let palette = theme.extended_palette();

                        container::Style {
                            background: Some(palette.background.weaker.color.into()),
                            ..Default::default()
                        }
                    })
                )
            })
            .height(Length::Fill)
            .width(Length::Fill)
            .spacing(5)
            .on_drag(Message::Dragged)
            .on_resize(5, Message::Resize)
            .style(|theme| {
                let palette = theme.extended_palette();
                pane_grid::Style {
                    hovered_split: pane_grid::Line {
                        color: palette.primary.weak.color,
                        width: 2.
                    },
                    ..pane_grid::default(theme)
                }
            })
            .into()
        }
        else {
            container(
                text("Додайте нові монітори, щоб вони з'явились у робочій області")
                .size(24)
            )
            .center(Length::Fill)
            .into()
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Monitor {
    pub name: String,
    pub ip: SocketAddrV4,
    pub hidden: bool,
    pub locked: bool,
    pub show_last_measurement: bool,
    #[serde(skip)]
    pub measurements: VecDeque<Measurement>,
    #[serde(skip)]
    pub show_ip: bool,
    #[serde(skip)]
    plot: PlotWidget,
    #[serde(skip)]
    low_battery_alerted: bool,
    #[serde(skip)]
    low_input_v_alerted: bool,
}

impl Default for Monitor {
    fn default() -> Self {
        Self {
            ip: SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8000),
            name: Default::default(),
            measurements: Default::default(),
            hidden: Default::default(),
            show_ip: Default::default(),
            show_last_measurement: true,
            locked: true,
            low_battery_alerted: false,
            low_input_v_alerted: false,
            plot: PlotWidgetBuilder::default()
            .with_tooltips(true)
            .with_x_tick_formatter(|tick| format_plot_time_display(tick.value))
            .with_tooltip_provider(|t| format!("{} {} {}", format_plot_time_display(t.x), t.y, measure_from_label(&t.series_label)))
            .with_autoscale_on_updates(true)
            .with_cursor_overlay(false)
            .build()
            .unwrap(),
        }
    }
}

impl Debug for Monitor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Monitor")
        .field("name", &self.name)
        .field("ip", &self.ip)
        .field("measurements", &"...")
        .finish()
    }
}

impl Clone for Monitor {
    fn clone(&self) -> Self {
        Self {
            name: self.name.clone(),
            ip: self.ip,
            measurements: self.measurements.clone(),
            show_ip: self.show_ip,
            hidden: self.hidden,
            ..Default::default()
        }
    }
}

impl Monitor {
    const LABEL_BATTERY: &str = "Напруга батареї, В";
    const LABEL_INPUT: &str = "Напруга входу, В";
    const LABEL_USAGE: &str = "Навантаження, Вт";

    pub fn new(name: String, ip: SocketAddrV4) -> Self {
        Self {
            name,
            ip,
            ..Default::default()
        }
    }

    pub fn update(&mut self, msg: Option<PlotUiMessage>) {
        if let Some(plot_msg) = msg {
            self.plot.update(plot_msg);
        }
    }

    fn clear_plot(&mut self) {
        self.plot.remove_series(Self::LABEL_BATTERY);
        self.plot.remove_series(Self::LABEL_INPUT);
        self.plot.remove_series(Self::LABEL_USAGE);
    }

    fn gen_series<'a, 'b>(&'a self, data: impl Iterator<Item = &'b Measurement>) -> Vec<Series> {
        let mut battery_v_points = Vec::with_capacity(data.size_hint().0);
        let mut input_v_points = Vec::with_capacity(data.size_hint().0);
        let mut usage_w_points = Vec::with_capacity(data.size_hint().0);

        for m in data {
            battery_v_points.push([get_time_point(m.dt), m.battery_v]);
            input_v_points.push([get_time_point(m.dt), m.input_v]);
            usage_w_points.push([get_time_point(m.dt), m.usage_w]);
        }

        let battery_v_series = Series::new(battery_v_points, iced_plot::MarkerStyle::circle(4.), iced_plot::LineStyle::Solid)
        .with_color(Color::from_rgb(0., 0.6, 0.))
        .with_label(Self::LABEL_BATTERY);

        let input_v_series = Series::new(input_v_points, iced_plot::MarkerStyle::circle(4.), iced_plot::LineStyle::Solid)
        .with_color(Color::from_rgb(0.6, 0., 0.))
        .with_label(Self::LABEL_INPUT);

        let usage_w_series = Series::new(usage_w_points, iced_plot::MarkerStyle::circle(4.), iced_plot::LineStyle::Solid)
        .with_color(Color::from_rgb(0., 0., 0.6))
        .with_label(Self::LABEL_USAGE);

        vec![battery_v_series, input_v_series, usage_w_series]
    }

    pub fn draw_data(&mut self) {
        self.clear_plot();

        let data = &self.measurements;
        if !data.is_empty() {
            let (s1, s2) = data.as_slices();
            for s in self.gen_series(s1.iter().chain(s2.iter())) {
                self.plot.add_series(s).unwrap();
            }
        }
        let limits = get_time_limits(Local::now());
        self.plot.set_x_lim(limits.0, limits.1);
    }

    fn update_measurements(&mut self, measurement: Measurement) {
        if self.measurements.len() >= 720 {
            self.measurements.pop_front();
        }
        self.measurements.push_back(measurement);
        self.draw_data();
    }

    fn last_measurement(&self) -> Option<&Measurement> {
        self.show_last_measurement.then_some(self.measurements.back()?)
    }

    fn view(&self, pane: pane_grid::Pane, _maximised: bool) -> Element<'_, Message> {        
        mouse_area(
            container(
                Stack::new()
                .push(
                    self.plot.view().map(move |msg| Message::PlotMessage(pane, msg))
                )
                .push_maybe(
                    self.last_measurement().map(|m| container(
                        m.view()
                    )
                    .padding(Padding::ZERO.top(105).left(3))
                    )
                )
                .width(Length::Fill)
                .height(Length::Fill)
            )
            .center(Length::Fill)
            // .style(style::pane_container)
        )
        .on_double_click(Message::Maximize(pane))
        .into()
    }
}

impl Measurement {
    pub fn view<'a, Message>(&'a self) -> Element<'a, Message>
    where Message: 'a
    {
        container(
            Column::new()
            .spacing(3)
            .push(text(format!("Режим роботи: {}", self.work_mode)))
            .push(text(format!("Напруга акумулятора: {} В", self.battery_v)))
            .push(text(format!("Вихідна напруга: {} В", self.output_v)))
            .push(text(format!("Вхідна напруга: {} В", self.input_v)))
            .push(text(format!("Навантаження: {} Вт", self.usage_w)))
            .push(text(format!("Частота: {} Гц", self.input_hz)))
        )
        .style(|theme: &iced::Theme| container::Style {
            background: Some(Color{ a: 0.7, ..theme.extended_palette().background.weaker.color }.into()),
            border: Border::default().rounded(10),
            ..Default::default()
        })
        .padding(10)
        .into()
    }
}

/// Returns `current` position in range as seconds from beginning ([`PLOT_TIME_START`])
fn get_time_point(current: DateTime<Local>) -> f64 {
    (current - *PLOT_TIME_START).as_seconds_f64()
}

/// Reverse to [`get_time_point`]. Formats plot value into time string in format "HH:MM:SS"
fn format_plot_time_display(value: f64) -> String {
    let delta = TimeDelta::try_seconds(value as i64).unwrap();
    (*PLOT_TIME_START + delta).format("%H:%M:%S").to_string()
}

fn get_time_limits(now: DateTime<Local>) -> (f64, f64) {
    let end = get_time_point(now);
    (end - LAST_HOURS as f64 * 3600., end)
}

fn measure_from_label(label: &str) -> &str {
    match label {
        Monitor::LABEL_BATTERY => "В",
        Monitor::LABEL_INPUT => "В",
        Monitor::LABEL_USAGE => "Вт",
        _ => "",
    }
}
