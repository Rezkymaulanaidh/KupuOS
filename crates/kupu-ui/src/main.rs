//! `kupu-ui` — jendela FLTK Kupu OS.
//!
//! Status scaffold: jendela kosong bergaya retro sebagai tempat launcher.
//! Implementasi launcher/dialog/pengaturan masuk Fase 3 (PRD §7.5).

use fltk::{app, enums::Color, prelude::*, window::Window};

fn main() {
    if std::env::args().any(|arg| arg == "-V" || arg == "--version") {
        println!("kupu-ui {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if let Err(err) = run_window() {
        eprintln!("kupu-ui: {err}");
        std::process::exit(1);
    }
}

fn run_window() -> Result<(), fltk::error::FltkError> {
    let app = app::App::default();
    let mut window = Window::new(240, 180, 720, 360, "Kupu — Assistant");
    window.set_color(Color::from_rgb(192, 192, 192));
    window.end();
    window.show();
    app.run()
}
