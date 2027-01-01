//! SerialCraft, the executable: the window of `serialcraft::ui`.

// No console behind the window on Windows.
#![windows_subsystem = "windows"]
// No unsafe code, as in the library.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::process::ExitCode;
use std::rc::Rc;

use eframe::egui;
use serialcraft::{display, former_name, opening, ui};

fn main() -> ExitCode {
    // Before the window: eframe reads its place as it opens.
    if let Err(error) = former_name::bring(ui::APP_ID) {
        eprintln!("the settings kept under a former name are read where they are: {error}");
    }
    if let Some(library) = display::missing_library() {
        opening::failed(ui::settings_path().as_deref(), || opening::without(library));
        return ExitCode::FAILURE;
    }
    // Known as the window is made, from its place kept; read as the application opens.
    let maximize = Rc::new(Cell::new(false));
    let asked = Rc::clone(&maximize);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(ui::TITLE)
            .with_app_id(ui::APP_ID)
            .with_icon(ui::icon())
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size(ui::MIN_SIZE),
        #[cfg(target_os = "linux")]
        event_loop_builder: display::through_x11().then(|| -> eframe::EventLoopBuilderHook {
            Box::new(|builder| {
                winit::platform::x11::EventLoopBuilderExtX11::with_x11(builder);
            })
        }),
        window_builder: display::maximized_once_shown().then(|| -> eframe::WindowBuilderHook {
            Box::new(move |window| {
                let (window, maximized) = display::not_yet_maximized(window);
                asked.set(maximized);
                window
            })
        }),
        ..Default::default()
    };
    match eframe::run_native(ui::APP_ID, options, Box::new(move |cc| Ok(Box::new(ui::App::system(cc, maximize.get()))))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            opening::failed(ui::settings_path().as_deref(), || match &error {
                eframe::Error::NoGlutinConfigs(_, cause) => opening::without_opengl(cause),
                error => opening::because(error),
            });
            ExitCode::FAILURE
        }
    }
}
