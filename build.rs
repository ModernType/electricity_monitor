fn main() {
    #[cfg(target_os = "windows")]
    windows_resources();
}

#[cfg(target_os = "windows")]
fn windows_resources() {
    winresource::WindowsResource::new().set_icon("icon.ico").compile().unwrap();
}