//! What the program kept under its former names: its settings and its window's place, in a folder of
//! that name. It was RSC up to 0.2.1, then zetaSerial, which no release carried but its sources did.
//! They are copied at the first start; the former folders are left as they are.

use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// The former names, as they named the folder, the latest first: what it kept is the most recent.
const FORMER_IDS: [&str; 2] = ["zetaserial", "rsc"];
/// The variables that named another settings file under these names, still understood.
const FORMER_SETTINGS_VARS: [&str; 2] = ["ZETASERIAL_SETTINGS", "RSC_SETTINGS"];
/// The settings.
const SETTINGS: &str = "settings.json";
/// The window's place, written by eframe.
const PLACE: &str = "app.ron";

/// Copies into the folder of `app_id` what the former ones hold and this one does not. To call
/// before the window opens: eframe reads its file then. After an error, `settings_file` names the
/// former settings, and the next start tries again.
pub fn bring(app_id: &str) -> io::Result<()> {
    eframe::storage_dir(app_id).map_or(Ok(()), |folder| bring_from(&former_folders(), &folder))
}

/// The settings file named by a former variable.
pub fn settings_named() -> Option<OsString> {
    FORMER_SETTINGS_VARS.iter().find_map(std::env::var_os)
}

/// The settings file of `app_id`, or the former one as long as it could not be copied.
pub fn settings_file(app_id: &str) -> Option<PathBuf> {
    Some(settings_of(&former_folders(), &eframe::storage_dir(app_id)?))
}

fn former_folders() -> Vec<PathBuf> {
    FORMER_IDS.iter().filter_map(|id| eframe::storage_dir(id)).collect()
}

/// The file of this name in the first of the folders that has it.
fn kept(folders: &[PathBuf], name: &str) -> Option<PathBuf> {
    folders.iter().map(|folder| folder.join(name)).find(|file| file.exists())
}

fn bring_from(former: &[PathBuf], folder: &Path) -> io::Result<()> {
    for name in [PLACE, SETTINGS] {
        let to = folder.join(name);
        if to.exists() {
            continue;
        }
        let Some(from) = kept(former, name) else { continue };
        fs::create_dir_all(folder)?;
        // Under another name first: a copy cut short is never taken for the settings.
        let part = folder.join(format!("{name}.part"));
        fs::copy(&from, &part)?;
        fs::rename(&part, &to)?;
    }
    Ok(())
}

fn settings_of(former: &[PathBuf], folder: &Path) -> PathBuf {
    let ours = folder.join(SETTINGS);
    if ours.exists() { ours } else { kept(former, SETTINGS).unwrap_or(ours) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The folders of a test: the former ones, the latest first, each with its two files, and the
    /// program's own, not there yet.
    fn folders(test: &str) -> (Vec<PathBuf>, PathBuf) {
        let root = std::env::temp_dir().join("serialcraft-tests").join(format!("former-{test}"));
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        let former = FORMER_IDS.map(|id| root.join(id)).to_vec();
        for (folder, id) in former.iter().zip(FORMER_IDS) {
            fs::create_dir_all(folder).unwrap();
            fs::write(folder.join(SETTINGS), format!("settings of {id}")).unwrap();
            fs::write(folder.join(PLACE), format!("place of {id}")).unwrap();
        }
        (former, root.join("serialcraft"))
    }

    #[test]
    fn the_first_start_brings_the_latest_settings_and_leaves_the_former_ones() {
        let (former, folder) = folders("first");
        bring_from(&former, &folder).unwrap();
        for (name, what) in [(SETTINGS, "settings"), (PLACE, "place")] {
            assert_eq!(fs::read_to_string(folder.join(name)).unwrap(), format!("{what} of zetaserial"));
            for (kept, id) in former.iter().zip(FORMER_IDS) {
                assert_eq!(fs::read_to_string(kept.join(name)).unwrap(), format!("{what} of {id}"), "left as it was");
            }
        }
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2, "nothing else is left behind");
        assert_eq!(settings_of(&former, &folder), folder.join(SETTINGS));
    }

    #[test]
    fn a_program_that_was_only_rsc_brings_its_settings() {
        let (former, folder) = folders("rsc");
        fs::remove_dir_all(&former[0]).unwrap();
        bring_from(&former, &folder).unwrap();
        assert_eq!(fs::read_to_string(folder.join(SETTINGS)).unwrap(), "settings of rsc");
        assert_eq!(fs::read_to_string(folder.join(PLACE)).unwrap(), "place of rsc");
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
        assert_eq!(settings_of(&former, &folder), former[0].join(SETTINGS));
    }

    #[test]
    fn without_former_settings_nothing_is_made() {
        let (former, folder) = folders("none");
        for kept in &former {
            fs::remove_dir_all(kept).unwrap();
        }
        bring_from(&former, &folder).unwrap();
        assert!(!folder.exists());
        assert_eq!(settings_of(&former, &folder), folder.join(SETTINGS));
    }
}
