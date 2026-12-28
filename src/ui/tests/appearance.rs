//! The window's theme: the desktop's one, where SerialCraft asks for it itself, and the one chosen.

use std::sync::mpsc::{Sender, channel};

use super::*;
use crate::desktop::Shade;

/// The window with the theme `chosen`, on a desktop the test plays.
fn on_a_desktop(chosen: settings::Theme, test: &str) -> (Harness<'static, App>, Sender<Shade>) {
    let path = test_settings(test);
    Settings { theme: chosen, ..Settings::default() }.save(&path).expect("settings written");
    let (say, said) = channel();
    let machine = Machine::of(FakePorts::default()).on_desktop(said);
    (Harness::builder().with_size(egui::vec2(1100.0, 720.0)).build_eframe(move |cc| App::new(&cc.egui_ctx, Some(path), machine, clock)), say)
}

/// What egui is asked for: it paints the window with it, and asks the same of the title bar.
fn asked(harness: &mut Harness<'static, App>) -> egui::ThemePreference {
    harness.run();
    harness.ctx.options(|options| options.theme_preference)
}

#[test]
fn the_system_theme_is_the_desktop_s_and_follows_it() {
    let (mut harness, desktop) = on_a_desktop(settings::Theme::System, "desktop-followed");
    for (shade, theme) in [(Shade::Light, egui::Theme::Light), (Shade::Dark, egui::Theme::Dark), (Shade::Light, egui::Theme::Light)] {
        desktop.send(shade).expect("the window listens");
        assert_eq!(asked(&mut harness), theme.into(), "{shade:?}");
        assert_eq!(harness.ctx.theme(), theme, "{shade:?}: the window");
        // Said once, it stays.
        assert_eq!(asked(&mut harness), theme.into(), "{shade:?}: later");
    }
}

#[test]
fn a_theme_chosen_wins_over_the_desktop_s() {
    for (chosen, other, theme) in
        [(settings::Theme::Light, Shade::Dark, egui::ThemePreference::Light), (settings::Theme::Dark, Shade::Light, egui::ThemePreference::Dark)]
    {
        let (mut harness, desktop) = on_a_desktop(chosen, &format!("desktop-{chosen:?}"));
        desktop.send(other).expect("the window listens");
        assert_eq!(asked(&mut harness), theme, "{chosen:?}");
    }
}

#[test]
fn a_desktop_that_says_nothing_leaves_the_system_s_theme_or_dark_under_linux() {
    let (mut harness, _desktop) = on_a_desktop(settings::Theme::System, "desktop-silent");
    // Under Linux nothing else gives it: dark is said, so that the title bar is dark as well.
    let expected = if cfg!(target_os = "linux") { egui::ThemePreference::Dark } else { egui::ThemePreference::System };
    assert_eq!(asked(&mut harness), expected);
}
