//! The desktop's theme under Linux, where the window library does not give it: asked of the desktop's
//! settings service (the XDG portal, over D-Bus), then followed when it changes. Elsewhere, the window
//! library gives it, and nothing is said here.

use std::sync::mpsc::{Receiver, channel};

/// The theme a desktop shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shade {
    Light,
    Dark,
}

impl Shade {
    /// The theme of the portal's `color-scheme`: 1 is dark, 2 is light, and 0, no preference, is
    /// light, as any value to come (the title bar the window draws under Wayland reads them so too).
    pub fn of(scheme: u32) -> Self {
        if scheme == 1 { Self::Dark } else { Self::Light }
    }
}

/// Starts the thread that says the desktop's theme: at start, then each time it changes, `wake` called
/// after each. A desktop that has no such service says nothing.
#[cfg(target_os = "linux")]
pub fn watch(wake: impl Fn() + Send + 'static) -> Receiver<Shade> {
    let (say, said) = channel();
    std::thread::spawn(move || {
        #[expect(clippy::let_underscore_must_use, reason = "no bus, or no more: the last theme said stays, and the settings still choose")]
        let _ = zbus::blocking::Connection::session().and_then(|bus| {
            portal::follow(&bus, |shade| {
                let heard = say.send(shade).is_ok();
                wake();
                heard
            })
        });
    });
    said
}

/// The window library gives the system's theme: nothing to say.
#[cfg(not(target_os = "linux"))]
pub fn watch(_wake: impl Fn() + Send + 'static) -> Receiver<Shade> {
    channel().1
}

#[cfg(target_os = "linux")]
mod portal {
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::{OwnedValue, Value};

    use super::Shade;

    pub const SERVICE: &str = "org.freedesktop.portal.Desktop";
    pub const PLACE: &str = "/org/freedesktop/portal/desktop";
    pub const SETTINGS: &str = "org.freedesktop.portal.Settings";
    pub const APPEARANCE: &str = "org.freedesktop.appearance";
    pub const SCHEME: &str = "color-scheme";

    /// Says the theme of the desktop on `bus`, then each one it changes to, until `say` answers that
    /// nobody listens any more, or the bus ends.
    pub fn follow(bus: &Connection, say: impl Fn(Shade) -> bool) -> zbus::Result<()> {
        let settings = Proxy::new(bus, SERVICE, PLACE, SETTINGS)?;
        // The changes are listened to before the first reading: none is lost between the two.
        let changes = settings.receive_signal_with_args("SettingChanged", &[(0, APPEARANCE), (1, SCHEME)])?;
        let first = settings.call::<_, _, OwnedValue>("Read", &(APPEARANCE, SCHEME)).ok();
        let later = changes.filter_map(|change| change.body().deserialize::<(String, String, OwnedValue)>().ok().map(|(_, _, value)| value));
        for value in first.into_iter().chain(later) {
            if let Some(shade) = shade(&value)
                && !say(shade)
            {
                break;
            }
        }
        Ok(())
    }

    /// The theme a value of the portal stands for. `Read` wraps its value once more than the signal does.
    pub fn shade(value: &Value<'_>) -> Option<Shade> {
        match value {
            Value::Value(inner) => shade(inner),
            Value::U32(scheme) => Some(Shade::of(*scheme)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Shade;

    #[test]
    fn only_dark_asked_for_is_dark() {
        for (scheme, expected) in [(0, Shade::Light), (1, Shade::Dark), (2, Shade::Light), (7, Shade::Light)] {
            assert_eq!(Shade::of(scheme), expected, "{scheme}");
        }
    }
}

/// The thread itself, on a bus and a settings service the tests start.
#[cfg(all(test, target_os = "linux"))]
pub(crate) mod bus_tests {
    use std::io::{BufRead, BufReader};
    use std::process::{Child, Command, Stdio};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use zbus::blocking::{Connection, connection::Builder};
    use zbus::zvariant::{OwnedValue, Value};

    use super::portal::{APPEARANCE, PLACE, SCHEME, SERVICE, SETTINGS, follow, shade};
    use super::*;

    /// No test waits longer than this for the bus.
    const DEADLINE: Duration = Duration::from_secs(5);

    #[test]
    fn a_value_is_read_wrapped_or_not_and_only_a_number() {
        assert_eq!(shade(&Value::U32(1)), Some(Shade::Dark));
        assert_eq!(shade(&Value::Value(Box::new(Value::U32(1)))), Some(Shade::Dark));
        assert_eq!(shade(&Value::from("dark")), None);
    }

    /// A bus of the test's own, ended with it.
    pub(crate) struct Bus(Child, pub(crate) String);

    impl Bus {
        pub(crate) fn start() -> Self {
            let mut daemon = Command::new("dbus-daemon")
                .args(["--session", "--nofork", "--nopidfile", "--print-address"])
                .stdout(Stdio::piped())
                .spawn()
                .expect("dbus-daemon runs (package dbus-daemon)");
            let mut address = String::new();
            BufReader::new(daemon.stdout.take().expect("its output")).read_line(&mut address).expect("its address");
            Self(daemon, address.trim().to_owned())
        }

        /// The thread of a window on this bus, and what it says.
        fn watched(&self) -> (JoinHandle<zbus::Result<()>>, Receiver<Shade>) {
            let (say, said) = channel();
            let window = Builder::address(self.1.as_str()).and_then(Builder::build).expect("a connection to the bus");
            (std::thread::spawn(move || follow(&window, |shade| say.send(shade).is_ok())), said)
        }

        /// A desktop on this bus, its settings service under its name.
        fn desktop(&self, scheme: u32) -> Desktop {
            let service = Builder::address(self.1.as_str())
                .and_then(|bus| bus.serve_at(PLACE, Settings(scheme)))
                .and_then(|bus| bus.name(SERVICE))
                .and_then(Builder::build);
            Desktop(service.expect("the service is there"))
        }
    }

    impl Drop for Bus {
        fn drop(&mut self) {
            self.0.kill().expect("the bus stops");
            self.0.wait().expect("the bus ends");
        }
    }

    /// The settings service of a desktop: it answers its colour scheme.
    struct Settings(u32);

    #[zbus::interface(name = "org.freedesktop.portal.Settings")]
    impl Settings {
        fn read(&self, namespace: &str, key: &str) -> zbus::fdo::Result<OwnedValue> {
            if (namespace, key) == (APPEARANCE, SCHEME) {
                Ok(Value::Value(Box::new(Value::U32(self.0))).try_into().expect("a value without a file"))
            } else {
                Err(zbus::fdo::Error::Failed(format!("{namespace} {key}: not here")))
            }
        }
    }

    struct Desktop(Connection);

    impl Desktop {
        fn change(&self, key: &str, value: u32) {
            self.0.emit_signal(None::<&str>, PLACE, SETTINGS, "SettingChanged", &(APPEARANCE, key, Value::U32(value))).expect("the signal goes");
        }
    }

    #[test]
    fn the_desktop_says_its_theme_then_each_change() {
        let bus = Bus::start();
        let desktop = bus.desktop(2);
        let (thread, said) = bus.watched();
        assert_eq!(said.recv_timeout(DEADLINE), Ok(Shade::Light), "at start");
        // Another setting says nothing of the theme.
        desktop.change("contrast", 1);
        desktop.change(SCHEME, 1);
        assert_eq!(said.recv_timeout(DEADLINE), Ok(Shade::Dark), "changed to dark");
        desktop.change(SCHEME, 0);
        assert_eq!(said.recv_timeout(DEADLINE), Ok(Shade::Light), "changed back");
        // The window gone, the next change ends the thread.
        drop(said);
        desktop.change(SCHEME, 1);
        thread.join().expect("no panic").expect("a quiet end");
    }

    #[test]
    fn a_service_that_comes_later_is_heard_and_the_bus_may_end() {
        let bus = Bus::start();
        let (thread, said) = bus.watched();
        assert!(said.recv_timeout(Duration::from_millis(300)).is_err(), "nobody to answer");
        let desktop = bus.desktop(2);
        let start = Instant::now();
        while said.recv_timeout(Duration::from_millis(50)) != Ok(Shade::Dark) {
            assert!(start.elapsed() < DEADLINE, "the service that came is not heard");
            desktop.change(SCHEME, 1);
        }
        // The bus gone, the thread ends with it.
        drop(bus);
        thread.join().expect("no panic").expect("a quiet end");
    }
}
