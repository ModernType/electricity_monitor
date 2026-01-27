// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use iced::{Font, Size, window};

use crate::ui::App;

mod ui;
mod data;
mod client;
mod storage;

fn report_panic_hook(info: &std::panic::PanicHookInfo) {
    rfd::MessageDialog::new()
    .set_title("Application Crashed")
    .set_level(rfd::MessageLevel::Error)
    .set_description(info.to_string())
    .set_buttons(rfd::MessageButtons::Ok)
    .show();
}

fn main() {
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    std::panic::set_hook(Box::new(report_panic_hook));

    iced::application::timed(
        App::new,
        App::update,
        App::subscription,
        App::view
    )
    .theme(App::theme)
    .window(window::Settings {
        icon: Some(window::icon::from_rgba(include_bytes!("icon.dat").to_vec(), 512, 512).unwrap()),
        min_size: Some(Size::new(800.0, 600.0)),
        ..Default::default()
    })
    .font(include_bytes!("ui/icons/MaterialIcons-Regular.ttf"))
    .font(include_bytes!("Roboto-VariableFont.ttf"))
    .default_font(Font::with_name("Roboto"))
    .title("Electricity Monitor")
    .exit_on_close_request(false)
    .run()
    .unwrap()
}
