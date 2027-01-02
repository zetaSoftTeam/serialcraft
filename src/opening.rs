//! What SerialCraft says when its window cannot open: on the terminal and, for who started it from the
//! menus and sees none, in a notification of the desktop under Linux, in a message elsewhere.

use std::fmt::Display;
use std::path::Path;

use crate::i18n;

/// Says why the window did not open, in the window's language, as `settings` keeps it.
pub fn failed(settings: Option<&Path>, why: impl FnOnce() -> String) {
    i18n::set_english(settings.is_some_and(in_english));
    let text = why();
    eprintln!("{text}");
    #[cfg(target_os = "linux")]
    if let Err(error) = zbus::blocking::connection::Builder::session().and_then(|bus| desktop::notify(bus, &text)) {
        eprintln!("no notification: {error}");
    }
    // Waits for its button: nothing else says it, and SerialCraft ends after it.
    #[cfg(not(target_os = "linux"))]
    rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error).set_title(crate::ui::TITLE).set_description(text).show();
}

/// Why the window library did not open the window. An OpenGL too old is told as one missing: it
/// is what Windows gives by itself, without the driver of the graphics card.
pub fn reason(error: &eframe::Error) -> String {
    match error {
        eframe::Error::NoGlutinConfigs(_, cause) => without_opengl(cause),
        eframe::Error::OpenGL(cause) => without_opengl(cause),
        error => because(error),
    }
}

/// Whether the settings file asks for English. It is only read: the window alone sets one aside, or
/// brings it to its version.
fn in_english(settings: &Path) -> bool {
    let kept = std::fs::read(settings).ok().and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    kept.is_some_and(|value| value["language"] == "en")
}

/// A library is not there: which, and what brings it.
pub fn without(library: &str) -> String {
    tr!(
        "SerialCraft ne peut pas ouvrir sa fenêtre : la bibliothèque {library} manque. Installez le paquet {library}-0 sous Debian et Ubuntu, {library} sous Fedora et Arch Linux, puis relancez SerialCraft.",
        "SerialCraft cannot open its window: the library {library} is missing. Install the package {library}-0 on Debian and Ubuntu, {library} on Fedora and Arch Linux, then start SerialCraft again."
    )
}

/// The graphics give nothing to draw with: `cause` alone, where the window library adds the forty
/// settings it asked for.
fn without_opengl(cause: &impl Display) -> String {
    let cause = cause.to_string();
    let cause = cause.trim_start_matches("OpenGL: ").trim_end_matches(['.', ' ']);
    tr!(
        "SerialCraft ne peut pas ouvrir sa fenêtre : aucun OpenGL utilisable sur cette machine ({cause}). Vérifiez le pilote de la carte graphique, puis relancez SerialCraft.",
        "SerialCraft cannot open its window: no usable OpenGL on this machine ({cause}). Check the graphics driver, then start SerialCraft again."
    )
}

/// Any other reason, as the window library gives it.
fn because(error: &impl Display) -> String {
    tr!("SerialCraft ne peut pas ouvrir sa fenêtre : {error}", "SerialCraft cannot open its window: {error}")
}

#[cfg(target_os = "linux")]
mod desktop {
    use std::collections::HashMap;
    use std::time::Duration;

    use zbus::blocking::{Proxy, connection::Builder};
    use zbus::zvariant::Value;

    pub const SERVICE: &str = "org.freedesktop.Notifications";
    pub const PLACE: &str = "/org/freedesktop/Notifications";
    /// SerialCraft ends after its notification: a desktop that does not answer does not hold it longer.
    const PATIENCE: Duration = Duration::from_secs(3);

    /// Shows `text` on the desktop of `bus`. Without the hint that names SerialCraft's entry: GNOME takes a
    /// notification away with the program it knows to have sent it.
    pub fn notify(bus: Builder<'_>, text: &str) -> zbus::Result<()> {
        let bus = bus.method_timeout(PATIENCE).build()?;
        let hints = HashMap::<&str, Value<'_>>::new();
        let notification = ("SerialCraft", 0_u32, "serialcraft", "SerialCraft", text, Vec::<&str>::new(), hints, -1_i32);
        Proxy::new(&bus, SERVICE, PLACE, SERVICE)?.call::<_, _, u32>("Notify", &notification).map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_missing_library_is_named_with_its_packages() {
        for english in [false, true] {
            i18n::set_english(english);
            let text = without("libxkbcommon-x11");
            assert!(text.contains("libxkbcommon-x11-0") && text.contains("Fedora"), "{text}");
            assert_eq!(text.contains("is missing"), english, "{text}");
        }
    }

    #[test]
    fn without_opengl_the_driver_is_named_and_the_cause_is_kept() {
        for english in [false, true] {
            i18n::set_english(english);
            let text = without_opengl(&"not found");
            assert!(text.contains("OpenGL") && text.contains("(not found)"), "{text}");
            assert_eq!(text.contains("driver"), english, "{text}");
        }
    }

    /// The words of egui_glow 0.36.2 before the OpenGL 1.1 of Windows.
    #[test]
    fn an_opengl_too_old_is_told_with_the_driver() {
        i18n::set_english(true);
        let told = reason(&eframe::Error::OpenGL("egui_glow requires opengl 2.0+. ".to_owned().into()));
        assert!(told.contains("graphics driver") && told.contains("(egui_glow requires opengl 2.0+)"), "{told}");
        let other = reason(&eframe::Error::AppCreation("no room".into()));
        assert!(other.contains("no room") && !other.contains("driver"), "{other}");
    }

    #[test]
    fn the_language_is_the_settings_one_and_the_file_stays() {
        let folder = crate::settings::test_folder("opening-language");
        let file = folder.join("settings.json");
        assert!(!in_english(&file), "no file: French, as the window");
        for (text, english) in [(r#"{"general":{},"language":"en"}"#, true), (r#"{"general":{},"language":"fr"}"#, false), ("{ cut", false)] {
            std::fs::write(&file, text).expect("the settings");
            assert_eq!(in_english(&file), english, "{text}");
            assert_eq!(std::fs::read_to_string(&file).expect("the settings"), text);
        }
        assert_eq!(std::fs::read_dir(&folder).expect("the folder").count(), 1, "nothing set aside");
    }
}

/// The notification itself, on a bus and a service the tests start.
#[cfg(all(test, target_os = "linux"))]
mod bus_tests {
    use std::collections::HashMap;
    use std::sync::mpsc::{Sender, channel};
    use std::time::{Duration, Instant};

    use zbus::blocking::connection::Builder;
    use zbus::zvariant::OwnedValue;

    use super::desktop::{PLACE, SERVICE, notify};
    use crate::desktop::bus_tests::Bus;

    /// A desktop's service: it hands on the title and the text it is asked to show.
    struct Shown(Sender<(String, String)>);

    #[zbus::interface(name = "org.freedesktop.Notifications")]
    impl Shown {
        #[expect(clippy::too_many_arguments, reason = "those of the desktop's service")]
        fn notify(
            &self,
            _program: &str,
            _replaces: u32,
            _icon: &str,
            title: String,
            text: String,
            _actions: Vec<String>,
            _hints: HashMap<String, OwnedValue>,
            _expires: i32,
        ) -> u32 {
            self.0.send((title, text)).expect("the test listens");
            1
        }
    }

    #[test]
    fn the_desktop_shows_why_the_window_did_not_open() {
        let bus = Bus::start();
        let (say, said) = channel();
        let _service = Builder::address(bus.1.as_str())
            .and_then(|bus| bus.serve_at(PLACE, Shown(say)))
            .and_then(|bus| bus.name(SERVICE))
            .and_then(Builder::build)
            .expect("the service is there");
        notify(Builder::address(bus.1.as_str()).expect("an address"), "why").expect("shown");
        assert_eq!(said.recv_timeout(Duration::from_secs(5)), Ok(("SerialCraft".to_owned(), "why".to_owned())));
    }

    #[test]
    fn a_desktop_without_notifications_does_not_hold_the_end() {
        let bus = Bus::start();
        let start = Instant::now();
        notify(Builder::address(bus.1.as_str()).expect("an address"), "why").expect_err("nobody shows it");
        assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    }
}
