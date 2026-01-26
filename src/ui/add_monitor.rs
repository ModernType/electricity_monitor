use std::net::{Ipv4Addr, SocketAddrV4};

use iced::{Alignment, Border, Color, Element, Length, Task, widget::{Column, Row, button, container, mouse_area, space, text, text_input}};

use super::Message as MainMessage;

#[derive(Debug, Clone)]
pub enum Message {
    Close,
    NameChanged(String),
    IpChanged(String),
    Add,
    OpenEdit(String, SocketAddrV4),
    Delete,
}

impl From<Message> for MainMessage {
    fn from(value: Message) -> Self {
        Self::AddMonitorMessage(value)
    }
}

pub struct AddMonitor {
    pub editing: Option<SocketAddrV4>,
    pub show: bool,
    name: String,
    ip_str: String,
    ip: SocketAddrV4,
    ip_err: bool,
}

impl Default for AddMonitor {
    fn default() -> Self {
        let ip = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 8000);
        Self {
            editing: None,
            show: false,
            name: String::new(),
            ip_str: ip.to_string(),
            ip,
            ip_err: false,
        }
    }
}

impl AddMonitor {
    pub fn update(&mut self, message: Message) -> Task<MainMessage> {
        match message {
            Message::Close => {
                return Task::done(MainMessage::ShowAddMonitor(false))
            },
            Message::IpChanged(ip_str) => {
                match ip_str.parse() {
                    Ok(ip) => {
                        self.ip = ip;
                        self.ip_err = false;
                    },
                    Err(_) => {
                        self.ip_err = true;
                    }
                }
                self.ip_str = ip_str;
            }
            Message::NameChanged(name) => {
                self.name = name;
            },
            Message::Add => {
                if !self.ip_err {
                    self.show = false;
                    return Task::done(super::Message::AddMonitor(self.name.clone(), self.ip, self.editing.take()))
                }
            },
            Message::OpenEdit(name, addr) => {
                self.show = true;
                self.name = name;
                self.ip = addr;
                self.ip_str = addr.to_string();
                self.editing = Some(addr);
            },
            Message::Delete => {
                self.show = false;
                return Task::done(super::monitor::Message::DeleteMonitor(self.editing.take().unwrap()).into());
            },
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        mouse_area(
            container(
                container(
                    Column::new()
                    .align_x(Alignment::Center)
                    .spacing(10)
                    .push(
                        text(
                            if self.editing.is_some() {
                                "Змінити монітор"
                            }
                            else {
                                "Додати монітор"
                            }
                        )
                        .size(20)
                    )
                    .push(
                        edit_field("Назва монітору", &self.name, Message::NameChanged)
                    )
                    .push(
                        edit_field("IP адреса для запиту інформації", &self.ip_str, Message::IpChanged)
                    )
                    .push(space().height(50))
                    .push(
                        Row::new()
                        .spacing(15)
                        .push(
                            if self.editing.is_some() {
                                button("Видалити")
                                .style(button::danger)
                                .on_press(Message::Delete)
                            }
                            else {
                                button("Відмінити")
                                .style(button::secondary)
                                .on_press(Message::Close)
                            }
                        )
                        .push(
                            button(
                                if self.editing.is_some() {
                                    "Змінити"
                                }
                                else {
                                    "Додати"
                                }
                            )
                            .style(button::primary)
                            .on_press(Message::Add)
                        )
                    )
                )
                .padding(15)
                .style(|theme| container::Style {
                    background: Some(theme.palette().background.into()),
                    border: Border::default().rounded(20),
                    ..Default::default()
                })
            )
            .center(Length::Fill)
            .padding(70)
            .style(|_theme| container::Style {
                background: Some(Color::BLACK.scale_alpha(0.3).into()),
                ..Default::default()
            })
        )
        .on_press(Message::Close)
        .into()
    }
}

fn edit_field<'a>(name: &'a str, value: &'a str, message: impl Fn(String) -> Message + 'a) -> Element<'a, Message> {
    Row::new()
    .spacing(7)
    .push(
        text(name)
    )
    .push(
        text_input(name, value)
        .on_input(message)
        .on_submit(Message::Add)
    )
    .into()
}