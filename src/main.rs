use crate::ui::App;

mod ui;
mod data;
mod client;

fn main() {
    iced::application::timed(
        App::new,
        App::update,
        App::subscription,
        App::view
    )
    .theme(App::theme)
    .font(include_bytes!("ui/icons/MaterialIcons-Regular.ttf"))
    .run()
    .unwrap()
}
