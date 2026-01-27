#[cfg(not(feature = "hot"))]
use std::time::Duration;
use std::{collections::BTreeMap, net::SocketAddrV4};

use iced::{Color, Shadow};
use iced::time::Instant;
use iced::{Element, Length, Subscription, Task, widget::{Stack, button, container, pane_grid::Pane}};

use crate::client::Client;
use crate::{data::Measurement, icon, ui::{ext::PushMaybe, monitor::MonitorLayout}};

mod monitor;
mod settings;
mod ext;
mod add_monitor;
mod side_menu;
mod icons;

pub use monitor::Monitor;

pub struct App {
    pub monitor_view: monitor::MonitorLayout,
    add_monitor: add_monitor::AddMonitor,
    client: crate::client::Client,
    side_menu: side_menu::SideMenu,
    theme: iced::Theme,
}

#[allow(clippy::enum_variant_names, clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum Message {
    MonitorsMessage(monitor::Message),
    AddMonitorMessage(add_monitor::Message),
    SideMenuMessage(side_menu::Message),
    ShowAddMonitor(bool),
    ShowSideMenu(bool),
    RequestData,
    DataRecieved(BTreeMap<Pane, Option<Measurement>>),
    AddMonitor(String, SocketAddrV4, Option<SocketAddrV4>),
    Save,
    Animate,
    ChangeTheme(iced::theme::Mode),
    Exit,
    DrawPlots,
}


impl App {
    pub fn new() -> (Self, Task<Message>) {
        let monitors = Self::load().unwrap_or_default();

        (
            Self {
                monitor_view: MonitorLayout::new(monitors),
                add_monitor: add_monitor::AddMonitor::default(),
                client: Client::new(),
                side_menu: side_menu::SideMenu::default(),
                theme: iced::Theme::CatppuccinLatte,
            },
            Task::batch([
                iced::system::theme().map(Message::ChangeTheme),
                Task::done(Message::RequestData),
                Task::done(Message::DrawPlots)
            ])
        )
    }

    pub fn update(&mut self, message: Message, now: Instant) -> Task<Message> {
        self.side_menu.now = now;

        match message {
            Message::MonitorsMessage(msg) => {
                self.monitor_view.update(msg)
            },
            Message::AddMonitorMessage(msg) => {
                self.add_monitor.update(msg)
            },
            Message::SideMenuMessage(msg) => {
                self.side_menu.update(msg)
            },
            
            Message::ShowAddMonitor(state) => {
                self.add_monitor.show = state;
                Task::none()
            },
            Message::ShowSideMenu(state) => {
                self.side_menu.show.go_mut(state, now);
                self.side_menu.update(side_menu::Message::Animate)
            },
            Message::AddMonitor(name, ip, edit) => {
                if let Some(addr) = edit {
                    if let Some(m) = self.monitor_view.find(addr) {
                        m.name = name;
                        m.ip = ip;
                    }
                    Task::none()
                }
                else {
                    self.monitor_view.update(monitor::Message::AddMonitor(Monitor::new(name, ip)))
                }
            },
            Message::RequestData => {
                println!("Requesting...");
                if let Some(monitors) = &self.monitor_view.monitors {
                    Task::perform(self.client.get_info(monitors.iter().map(|(p, m)| (*p, m.ip)).collect()), Message::DataRecieved)
                }
                else {
                    Task::none()
                }
            },
            Message::DataRecieved(new) => {
                Task::batch(
                    new.into_iter()
                    .filter_map(|(pane, m)| Some((pane, m?)))
                    .map(|(pane, m)| Task::done(monitor::Message::UpdatePlot(pane, m).into()))
                )
                .chain(Task::done(Message::Save))
            },
            Message::Save => {
                self.save();
                Task::none()
            },
            Message::Animate => {
                Task::done(side_menu::Message::Animate.into())
            },
            Message::ChangeTheme(mode) => {
                self.side_menu.mode_selected = mode;
                self.theme = match mode {
                    iced::theme::Mode::Light | iced::theme::Mode::None => iced::Theme::CatppuccinLatte,
                    iced::theme::Mode::Dark => iced::Theme::CatppuccinMocha,
                };
                Task::none()
            },
            Message::Exit => {
                self.save();
                iced::exit()
            },
            Message::DrawPlots => {
                if let Some(monitors) = self.monitor_view.monitors.as_mut() {
                    monitors.iter_mut().for_each(|(_, m)| m.draw_data());
                }
                Task::none()
            },
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        Stack::new()
        .push(
            self.monitor_view.view().map(Into::into)
        )
        .push(
            self.side_menu.view(self.monitor_view.iter()).map(Into::into)
        )
        .push(
            container(
                button(
                    if self.side_menu.show.value() {
                        icon!(arrow_back)
                    }
                    else {
                        icon!(menu)
                    }
                    .size(24)
                    .width(Length::Shrink)
                    .height(Length::Shrink)
                )
                .style(|theme, status| {
                    let mut style = button::primary(theme, status);
                    style.shadow = Shadow { blur_radius: 10., color: Color::BLACK.scale_alpha(0.35), offset: iced::Vector::new(0., 0.) };
                    style
                })
                .on_press(Message::ShowSideMenu(!self.side_menu.show.value()))
            )
            .padding(20)
        )
        .push_maybe(
            self.add_monitor.show.then(|| self.add_monitor.view().map(Into::into))
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub fn is_animating(&self) -> bool {
        self.side_menu.is_animating()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            #[cfg(debug_assertions)]
            iced::time::every(Duration::from_secs(5)).map(|_| Message::RequestData),
            #[cfg(not(debug_assertions))]
            iced::time::every(Duration::from_secs(60)).map(|_| Message::RequestData),
            if self.is_animating() { iced::window::frames().map(|_| Message::Animate) } else { Subscription::none() },
            iced::system::theme_changes().map(Message::ChangeTheme),
            iced::window::close_requests().map(|_| Message::Exit)
        ])
    }

    pub fn theme(&self) -> iced::Theme {
        self.theme.clone()
    }
}

