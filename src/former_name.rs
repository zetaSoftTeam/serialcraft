//! What the program kept while it was named RSC, up to 0.2.1: its settings and its window's place,
//! in a folder of that name. They are copied at the first start; the former folder is left as it is.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The former name, as it named the folder.
const FORMER_ID: &str = "rsc";
/// The variable that named another settings file, still understood.
pub const FORMER_SETTINGS_VAR: &str = "RSC_SETTINGS";
/// The settings.
const SETTINGS: &str = "settings.json";
/// The window's place, written by eframe.
const PLACE: &str = "app.ron";

/// Copies into the folder of `app_id` what the former one holds and this one does not. To call
/// before the window opens: eframe reads its file then. After an error, `settings_file` names the
/// former settings, and the next start tries again.
pub fn bring(app_id: &str) -> io::Result<()> {
    match (eframe::storage_dir(FORMER_ID), eframe::storage_dir(app_id)) {
        (Some(former), Some(folder)) => bring_from(&former, &folder),
        _ => Ok(()),
    }
}

/// The settings file of `app_id`, or the former one as long as it could not be copied.
pub fn settings_file(app_id: &str) -> Option<PathBuf> {
    let folder = eframe::storage_dir(app_id)?;
    Some(eframe::storage_dir(FORMER_ID).map_or_else(|| folder.join(SETTINGS), |former| settings_of(&former, &folder)))
}

fn bring_from(former: &Path, folder: &Path) -> io::Result<()> {
    for name in [PLACE, SETTINGS] {
        let (from, to) = (former.join(name), folder.join(name));
        if to.exists() || !from.exists() {
            continue;
        }
        fs::create_dir_all(folder)?;
        // Under another name first: a copy cut short is never taken for the settings.
        let part = folder.join(format!("{name}.part"));
        fs::copy(&from, &part)?;
        fs::rename(&part, &to)?;
    }
    Ok(())
}

fn settings_of(former: &Path, folder: &Path) -> PathBuf {
    let (kept, ours) = (former.join(SETTINGS), folder.join(SETTINGS));
    if !ours.exists() && kept.exists() { kept } else { ours }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two folders of a test, the former one with its two files, the other not there yet.
    fn folders(test: &str) -> (PathBuf, PathBuf) {
        let root = std::env::temp_dir().join("zetaserial-tests").join(format!("former-{test}"));
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        let (former, folder) = (root.join("rsc"), root.join("zetaserial"));
        fs::create_dir_all(&former).unwrap();
        fs::write(former.join(SETTINGS), "former settings").unwrap();
        fs::write(former.join(PLACE), "former place").unwrap();
        (former, folder)
    }

    #[test]
    fn the_first_start_brings_the_former_settings_and_leaves_them_there() {
        let (former, folder) = folders("first");
        bring_from(&former, &folder).unwrap();
        for (name, text) in [(SETTINGS, "former settings"), (PLACE, "former place")] {
            assert_eq!(fs::read_to_string(folder.join(name)).unwrap(), text);
            assert_eq!(fs::read_to_string(former.join(name)).unwrap(), text, "left as it was");
        }
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2, "nothing else is left behind");
        assert_eq!(settings_of(&former, &folder), folder.join(SETTINGS));
    }

    #[test]
    fn settings_already_there_are_never_written_over() {
        let (former, folder) = folders("already");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join(SETTINGS), "newer").unwrap();
        bring_from(&former, &folder).unwrap();
        assert_eq!(fs::read_to_string(folder.join(SETTINGS)).unwrap(), "newer");
    }

    #[test]
    fn settings_that_cannot_be_copied_are_read_where_they_are() {
        let (former, folder) = folders("refused");
        // A file where the folder should be: nothing can be written into it.
        fs::write(&folder, "").unwrap();
        assert!(bring_from(&former, &folder).is_err());
        assert_eq!(settings_of(&former, &folder), former.join(SETTINGS));
    }

    #[test]
    fn without_former_settings_nothing_is_made() {
        let (former, folder) = folders("none");
        fs::remove_dir_all(&former).unwrap();
        bring_from(&former, &folder).unwrap();
        assert!(!folder.exists());
        assert_eq!(settings_of(&former, &folder), folder.join(SETTINGS));
    }
}
