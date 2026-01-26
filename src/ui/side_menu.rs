use std::net::SocketAddrV4;

use iced::Padding;
use iced::time::Instant;

use iced::Alignment;
use iced::Animation;
use iced::Border;
use iced::Color;
use iced::Length;
use iced::Task;
use iced::Element;
use iced::border::Radius;
use iced::widget::Column;
use iced::widget::Row;
use iced::widget::Stack;
use iced::widget::button;
use iced::widget::container;
use iced::widget::mouse_area;
use iced::widget::pane_grid::Pane;
use iced::widget::scrollable;
use iced::widget::space;
use iced::widget::text;

use crate::icon;
use crate::ui::ext::PushMaybe;
use crate::ui::monitor::Monitor;

use super::Message as MainMessage;

pub struct SideMenu {
    pub show: Animation<bool>,
    pub now: Instant,
    pub mode_selected: iced::theme::Mode,
}

impl Default for SideMenu {
    fn default() -> Self {
        Self {
            show: Animation::new(false)
                .quick()
                .easing(iced::animation::Easing::EaseInOut),
            now: iced::time::Instant::now(),
            mode_selected: iced::theme::Mode::Light,
        }
    }
}

impl SideMenu {
    pub fn update(&mut self, message: Message) -> Task<MainMessage> {
        match message {
            Message::Animate => Task::none(),
            Message::AddMonitor => {
                Task::done(super::Message::ShowAddMonitor(true))
            },
            Message::Toggle(pane, hidden) => {
                Task::done(super::monitor::Message::Toggle(pane, hidden).into())
            },
            Message::ShowIp(pane, state) => {
                Task::done(super::monitor::Message::ToggleIpVisible(pane, state).into())
            },
            Message::EditMonitor(name, addr) => {
                Task::done(super::add_monitor::Message::OpenEdit(name, addr).into())
            },
            Message::ChangeTheme(mode) => {
                Task::done(MainMessage::ChangeTheme(mode))
            }
        }
    }

    pub fn view<'a>(&'a self, monitors: Option<impl Iterator<Item = (&'a Pane, &'a Monitor)>>) -> Element<'a, Message> {
        Stack::new()
        .push(
            container(
                space()
                .height(Length::Fill)
                .width(Length::Fill)
            )
            .style(|_| container::Style {
                background: Some(Color { a: self.show.interpolate(0.0, 0.3, self.now), ..Color::BLACK }.into()),
                ..Default::default()
            })
        )
        .push(
            container(
                Column::new()
                .spacing(30)
                .align_x(Alignment::Center)
                .push(
                    Row::new()
                    .push(
                        space()
                        .width(30)
                    )
                    .push(
                        text("Монітор")
                        .wrapping(text::Wrapping::None)
                        .size(30)
                        .width(Length::Fill)
                        .center()
                    )
                )
                .push(
                    Row::new()
                    .align_y(Alignment::Center)
                    .spacing(20)
                    .push(
                        button(
                            match self.mode_selected {
                                iced::theme::Mode::Light | iced::theme::Mode::None => icon!(light_mode),
                                iced::theme::Mode::Dark => icon!(dark_mode),
                            }
                            .size(32)
                        )
                        .style(button::subtle)
                        .on_press(Message::ChangeTheme(opposite_mode(self.mode_selected)))
                    )
                    .push(
                        button(
                            text("Додати монітор")
                            .wrapping(text::Wrapping::None)
                        )
                        .on_press(Message::AddMonitor)
                    )
                )
                .push_maybe(
                    monitors.map(|monitors| scrollable(
                            {
                                let mut monitors = monitors.collect::<Vec<_>>();
                                monitors.sort_by(|(_, m1), (_, m2)| m1.name.cmp(&m2.name));
                                monitors.into_iter().fold(
                                    Column::new()
                                    .spacing(5),
                                    |col, (p, m)| col.push(m.view_menu(*p))
                                )
                            }
                        )
                    )
                )
                .height(Length::Fill)
                .width(Length::Fill)
            )
            .padding(10)
            .height(Length::Fill)
            .width(
                self.show.interpolate(0., 300., self.now)
            )
            .style(|theme: &iced::Theme| {
                let palette = theme.extended_palette();
                container::Style { 
                    background: Some(palette.background.weakest.color.into()),
                    border: Border::default().rounded(Radius::new(0).right(20)),
                    ..Default::default()
                }
            })
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub fn is_animating(&self) -> bool {
        self.show.is_animating(self.now)
    }
}

impl Monitor {
    fn view_menu(&self, pane: Pane) -> Element<'_, Message> {
        Row::new()
        .align_y(Alignment::Center)
        .push(
            text(
                if self.show_ip {
                    format!("{} ({})", &self.name, &self.ip)
                }
                else {
                    self.name.clone()
                }
            )
            .width(Length::Fill)
        )
        .push(
            container(
                mouse_area(
                    if self.show_ip {
                        icon!(visibility)
                    }
                    else {
                        icon!(visibility_off)
                    }
                )
                .on_press(Message::ShowIp(self.ip, true))
                .on_release(Message::ShowIp(self.ip, false))
                .on_exit(Message::ShowIp(self.ip, false))
                .interaction(iced::mouse::Interaction::Pointer)
            )
            .padding(Padding::ZERO.horizontal(8))
        )
        .push(
            button(icon!(edit))
            .style(button::subtle)
            .on_press(Message::EditMonitor(self.name.clone(), self.ip))
        )
        .push(
            button(
                if self.hidden {
                    icon!(open_in_new_off)
                }
                else {
                    icon!(open_in_new)
                }
            )
            .style(button::subtle)
            .on_press(Message::Toggle(pane, self.hidden))
        )
        .width(Length::Fill)
        .into()
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Animate,
    AddMonitor,
    Toggle(Pane, bool),
    ChangeTheme(iced::theme::Mode),
    ShowIp(SocketAddrV4, bool),
    EditMonitor(String, SocketAddrV4),
}

impl From<Message> for MainMessage {
    fn from(value: Message) -> Self {
        Self::SideMenuMessage(value)
    }
}

fn opposite_mode(mode: iced::theme::Mode) -> iced::theme::Mode {
    match mode {
        iced::theme::Mode::Light | iced::theme::Mode::None => iced::theme::Mode::Dark,
        iced::theme::Mode::Dark => iced::theme::Mode::Light,
    }
}
