mod audio;
mod game;
mod levels;
mod render;
mod session;
mod storage;
mod ui;

fn main() -> Result<(), frame_macos::RunError> {
    let name = env!("APP_DISPLAY_NAME");
    frame_macos::run(frame_macos::AppConfig::new(name, name), ui::build_content)
}
