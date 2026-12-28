//! The way to the screen, where a system needs one of its own.
//!
//! Under WSL: its Wayland server (Weston) can stop on the title bar and the borders a window draws
//! itself: they are kept in a memory that grows once sent, and the server goes on reading where it
//! was (microsoft/wslg#1386). SerialCraft then closes as it starts. Through X11, Windows draws the frame,
//! and nothing of that is sent.
//!
//! A window closed maximized: eframe makes it hidden until its first image is drawn. Under Windows,
//! winit maximizes a window by showing it: it came up empty, went away, then came back with its
//! content (emilk/egui#7746, without this from eframe 0.37 on). Through X11, the window manager does
//! not hear what a hidden window asks: it came back as large but not maximized, where the bars of the
//! desktop leave it room enough (`ui` maximizes one too high for the screen). On both, it opens at its
//! size, with its content, and is maximized then.

use std::path::Path;

use eframe::egui::ViewportBuilder;

/// There under WSL only, with its graphical part.
const WSLG: &str = "/mnt/wslg";

/// What the window loads to go through X11: one missing, and it could not open at all.
const X11_LIBRARIES: [&str; 5] = ["libX11.so.6", "libX11-xcb.so.1", "libXcursor.so.1", "libXi.so.6", "libxkbcommon-x11.so.0"];

/// Whether the window goes through X11 rather than Wayland: under WSL, with an X11 display and all it takes.
pub fn through_x11() -> bool {
    chosen(std::env::var("DISPLAY").is_ok_and(|display| !display.is_empty()), Path::exists)
}

fn chosen(x11_display: bool, exists: impl Fn(&Path) -> bool) -> bool {
    // Debian and Ubuntu; Fedora and openSUSE; Arch.
    let folders = [format!("/usr/lib/{}-linux-gnu", std::env::consts::ARCH), "/usr/lib64".to_owned(), "/usr/lib".to_owned()];
    x11_display && exists(Path::new(WSLG)) && X11_LIBRARIES.iter().all(|library| folders.iter().any(|folder| exists(&Path::new(folder).join(library))))
}

/// Whether a window to open maximized is maximized only once it shows.
pub fn maximized_once_shown() -> bool {
    let wayland = ["WAYLAND_DISPLAY", "WAYLAND_SOCKET"].iter().any(|name| std::env::var(name).is_ok_and(|value| !value.is_empty()));
    once_shown(std::env::consts::OS, through_x11() || !wayland)
}

fn once_shown(system: &str, x11: bool) -> bool {
    system == "windows" || (system == "linux" && x11)
}

/// The window to make, without its being maximized; and whether it was to be.
pub fn not_yet_maximized(window: ViewportBuilder) -> (ViewportBuilder, bool) {
    let maximized = window.maximized == Some(true);
    (window.with_maximized(false), maximized)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// macOS and Wayland maximize a hidden window as they should: there, it would only be seen to grow.
    #[test]
    fn a_window_is_maximized_once_shown_where_it_must_be() {
        assert!(once_shown("windows", false) && once_shown("linux", true));
        assert!(!once_shown("linux", false) && !once_shown("macos", true));
    }

    #[test]
    fn a_window_to_maximize_is_made_at_its_size() {
        let at = |maximized| ViewportBuilder { maximized, ..ViewportBuilder::default().with_inner_size([1920.0, 1017.0]) };
        assert_eq!(not_yet_maximized(at(Some(true))), (at(Some(false)), true));
        assert_eq!(not_yet_maximized(at(Some(false))), (at(Some(false)), false));
        assert_eq!(not_yet_maximized(at(None)), (at(Some(false)), false));
    }

    /// A system with these libraries in `/usr/lib64`, under WSL or not.
    fn system(wsl: bool, libraries: &[&str]) -> impl Fn(&Path) -> bool {
        let there: Vec<_> = libraries.iter().map(|library| Path::new("/usr/lib64").join(library)).collect();
        move |path| (wsl && path == Path::new(WSLG)) || there.iter().any(|library| library == path)
    }

    #[test]
    fn under_wsl_the_window_goes_through_x11() {
        assert!(chosen(true, system(true, &X11_LIBRARIES)));
    }

    #[test]
    fn elsewhere_wayland_stays() {
        assert!(!chosen(true, system(false, &X11_LIBRARIES)));
    }

    #[test]
    fn under_wsl_wayland_stays_when_x11_could_not_open() {
        assert!(!chosen(false, system(true, &X11_LIBRARIES)), "no X11 display");
        for missing in X11_LIBRARIES {
            let others: Vec<_> = X11_LIBRARIES.into_iter().filter(|library| *library != missing).collect();
            assert!(!chosen(true, system(true, &others)), "without {missing}");
        }
    }
}
