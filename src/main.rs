use iced::Font;

use crate::ui::App;

mod ui;
mod data;
mod client;
mod storage;

fn main() {
    #[cfg(target_arch = "wasm32")]
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    iced::application::timed(
        App::new,
        App::update,
        App::subscription,
        App::view
    )
    .theme(App::theme)
    .font(include_bytes!("ui/icons/MaterialIcons-Regular.ttf"))
    .font(include_bytes!("Roboto-VariableFont.ttf"))
    .default_font(Font::with_name("Roboto"))
    .run()
    .unwrap()
}
