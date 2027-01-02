//! `build.sh`, alone in a folder of its own with false tools as its whole PATH: what it refuses, what
//! it asks of cargo, and which program it puts where. The cargo it finds is false too: it compiles
//! nothing, and the programs it would have made are there already, each saying what it was built for.
//!
//! Linux and macOS only, as the false tools are scripts; each system is played on both, `uname`
//! being false as well. Not seen: what cargo, zig and codesign really make, and what the Linux
//! installation does with its files (`packaging/linux`).

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const LINUX: (&str, &str) = ("Linux", "x86_64");
const MAC: (&str, &str) = ("Darwin", "arm64");
const ARM_TARGET: &str = "aarch64-unknown-linux-gnu";
const X86_TARGET: &str = "x86_64-unknown-linux-gnu";

/// The programs of the system `build.sh` works with.
const REAL: [&str; 9] = ["bash", "cat", "cp", "dirname", "grep", "head", "mkdir", "rm", "sed"];

/// One false tool for every name: it writes its call down, but for the questions about the machine.
/// A build fails when `FAILING` is set.
const TOOL: &str = r#"#!/bin/sh
name=${0##*/}
case "$name $*" in
    "uname -s") echo "$SYSTEM"; exit ;;
    "uname -m") echo "$MACHINE"; exit ;;
    "rustup target list --installed") exec cat "$BENCH/targets" ;;
esac
echo "$name $*" >>"$BENCH/calls"
case "$name $*" in
    "cargo "*) [ -z "$FAILING" ] || exit 101 ;;
esac
"#;

/// A folder with `build.sh`, the files it reads and its false tools; removed at the end.
struct Bench {
    folder: PathBuf,
}

/// What `build.sh` said and did: its calls name the folder of the bench `.`.
struct Outcome {
    status: Option<i32>,
    told: String,
    calls: Vec<String>,
}

impl Bench {
    fn new(test: &str) -> Self {
        let folder = std::env::temp_dir().join("serialcraft-tests").join(format!("build-{test}-{}", std::process::id()));
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("what an earlier run left, removed");
        }
        fs::create_dir_all(&folder).expect("the folder of the bench");
        // The system's own temporary folder may be a link: `build.sh` names the folder it leads to.
        let bench = Self { folder: folder.canonicalize().expect("the folder of the bench") };
        // Read when the test runs, from the folder cargo runs it in: a text taken at build time could
        // be that of a mutated copy, built in the same folder.
        for name in ["build.sh", "packaging/macos/Info.plist.in"] {
            bench.write(name, &fs::read_to_string(name).expect(name));
        }
        bench.write("Cargo.toml", "[package]\nname = \"serialcraft\"\nversion = \"1.2.3\"\n\n[dependencies.other]\nversion = \"9.9.9\"\n");
        bench.write("assets/serialcraft.icns", "the icon");
        bench.write("scripts/verify.sh", "echo \"$BENCH/named by the gate\"\n");
        bench.write("targets", &format!("{ARM_TARGET}\n{X86_TARGET}\n"));
        bench.write("calls", "");
        bench.built("target/release", "this machine");
        for target in [ARM_TARGET, X86_TARGET] {
            bench.built(&format!("target/{target}/release"), target);
        }
        bench.script("tool", TOOL);
        for name in ["cargo", "cargo-zigbuild", "codesign", "open", "rustup", "uname"] {
            bench.link(&bench.folder.join("tool"), &format!("bin/{name}"));
        }
        for name in ["packaging/linux/lay-out.sh", "packaging/linux/install.sh", "target/install/install.sh"] {
            bench.link(&bench.folder.join("tool"), name);
        }
        for name in REAL {
            let real = ["/usr/bin", "/bin"].iter().map(|place| Path::new(place).join(name)).find(|path| path.exists());
            bench.link(&real.unwrap_or_else(|| panic!("{name} is not on this system")), &format!("bin/{name}"));
        }
        bench
    }

    /// The path of a file of the bench, its folder made.
    fn place(&self, name: &str) -> PathBuf {
        let path = self.folder.join(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("the folder of the file");
        path
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.place(name), text).unwrap_or_else(|error| panic!("{name}: {error}"));
    }

    fn script(&self, name: &str, text: &str) {
        self.write(name, text);
        fs::set_permissions(self.folder.join(name), fs::Permissions::from_mode(0o755)).expect("the script can be run");
    }

    fn link(&self, to: &Path, name: &str) {
        symlink(to, self.place(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
    }

    /// A program cargo made in this folder: run, it writes down that it started.
    fn built(&self, folder: &str, what_for: &str) {
        self.script(&format!("{folder}/serialcraft"), &program(what_for));
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.folder.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
    }

    /// What `build/` holds, folder by folder.
    fn folders(&self) -> Vec<String> {
        let Ok(entries) = fs::read_dir(self.folder.join("build")) else { return Vec::new() };
        let mut names: Vec<String> = entries.map(|entry| entry.expect("an entry").file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    }

    fn command(&self, (system, machine): (&str, &str), arguments: &[&str]) -> Command {
        let mut build = Command::new(self.folder.join("bin/bash"));
        build
            .arg(self.folder.join("build.sh"))
            .args(arguments)
            .current_dir(&self.folder)
            .env_clear()
            .env("PATH", self.folder.join("bin"))
            .env("BENCH", &self.folder)
            .env("SYSTEM", system)
            .env("MACHINE", machine)
            .env("CARGO_TARGET_DIR", self.folder.join("target"))
            .stdin(Stdio::null());
        build
    }

    /// Ends once every program `build.sh` started has: they hold its output.
    fn outcome(&self, mut build: Command) -> Outcome {
        self.write("calls", "");
        let output = build.output().expect("build.sh starts");
        let here = |text: &str| text.replace(&self.folder.display().to_string(), ".");
        let told = [output.stdout, output.stderr].map(|bytes| String::from_utf8(bytes).expect("build.sh speaks UTF-8")).concat();
        Outcome { status: output.status.code(), told: here(&told), calls: here(&self.read("calls")).lines().map(str::to_owned).collect() }
    }

    fn run(&self, machine: (&str, &str), arguments: &[&str]) -> Outcome {
        self.outcome(self.command(machine, arguments))
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        // No panic here: it would hide the one of the test.
        if let Err(error) = fs::remove_dir_all(&self.folder) {
            eprintln!("{}: {error}", self.folder.display());
        }
    }
}

impl Outcome {
    /// It stopped with this code, said this, and called nothing.
    fn refused(&self, status: i32, why: &str) {
        assert_eq!(self.status, Some(status), "{}", self.told);
        assert!(self.told.contains(why), "{}", self.told);
        assert!(self.calls.is_empty(), "{:?}", self.calls);
    }

    /// It succeeded, with these calls and no other.
    fn made(&self, calls: &[&str]) {
        assert_eq!(
            (self.status, self.calls.as_slice()),
            (Some(0), calls.iter().map(|call| (*call).to_owned()).collect::<Vec<_>>().as_slice()),
            "{}",
            self.told
        );
    }
}

fn program(what_for: &str) -> String {
    format!("#!/bin/sh\necho \"started: built for {what_for}\" >>\"$BENCH/calls\"\n")
}

const BUILD: &str = "cargo build --release --manifest-path ./Cargo.toml";

#[test]
fn an_unknown_option_or_two_at_once_are_refused() {
    let bench = Bench::new("options");
    for arguments in [&["--fast"][..], &["--run", "--install"], &["--linux-x86", "--linux-arm64"], &["--run", "--run"], &[""]] {
        bench.run(LINUX, arguments).refused(2, "usage: ");
    }
    assert!(bench.folders().is_empty(), "{:?}", bench.folders());
}

#[test]
fn each_machine_has_its_folder() {
    for (system, machine, folder) in
        [("Linux", "x86_64", "linux-x86"), ("Linux", "aarch64", "linux-arm64"), ("Linux", "arm64", "linux-arm64"), ("FreeBSD", "amd64", "FreeBSD-amd64")]
    {
        let bench = Bench::new(&format!("machine-{system}-{machine}"));
        let outcome = bench.run((system, machine), &[]);
        outcome.made(&[BUILD]);
        assert_eq!(outcome.told, format!("-> ./build/{folder}/serialcraft\n"));
        assert_eq!(bench.folders(), [folder]);
        assert_eq!(bench.read(&format!("build/{folder}/serialcraft")), program("this machine"));
    }
}

#[test]
fn a_build_for_an_older_linux_asks_for_its_glibc_and_takes_its_own_program() {
    for (option, target, folder) in [("--linux-arm64", ARM_TARGET, "linux-arm64"), ("--linux-x86", X86_TARGET, "linux-x86")] {
        let bench = Bench::new(&format!("older{option}"));
        bench.run(LINUX, &[option]).made(&[&format!("cargo zigbuild --release --manifest-path ./Cargo.toml --target {target}.2.31")]);
        assert_eq!(bench.folders(), [folder]);
        assert_eq!(bench.read(&format!("build/{folder}/serialcraft")), program(target));
    }
}

#[test]
fn a_missing_tool_or_target_is_told_with_the_command_that_installs_it() {
    let bench = Bench::new("missing");
    bench.write("targets", &format!("{X86_TARGET}\n{ARM_TARGET}hf\n"));
    bench.run(LINUX, &["--linux-arm64"]).refused(1, &format!("target missing: rustup target add {ARM_TARGET}\n"));
    fs::remove_file(bench.folder.join("bin/cargo-zigbuild")).expect("the tool was there");
    bench.run(LINUX, &["--linux-x86"]).refused(1, "cargo-zigbuild is missing: cargo install cargo-zigbuild\n");
    assert!(bench.folders().is_empty(), "{:?}", bench.folders());
}

/// A target found at the head of a list longer than a pipe holds (64 KiB): a search that stops there
/// leaves rustup with the rest of its list to write.
#[test]
fn a_target_is_found_in_a_list_longer_than_a_pipe_holds() {
    let bench = Bench::new("long-list");
    bench.write("targets", &format!("{X86_TARGET}\n{}", "some-other-target\n".repeat(40_000)));
    let outcome = bench.run(LINUX, &["--linux-x86"]);
    assert_eq!((outcome.status, outcome.told.as_str()), (Some(0), "-> ./build/linux-x86/serialcraft\n"));
}

/// The programs of an earlier build are still in cargo's folder: they are not taken for this one's.
#[test]
fn a_build_that_fails_leaves_the_program_in_place() {
    for (machine, options, kept) in [
        (LINUX, &[][..], "build/linux-x86/serialcraft"),
        (LINUX, &["--run"], "build/linux-x86/serialcraft"),
        (LINUX, &["--install"], "build/linux-x86/serialcraft"),
        (LINUX, &["--linux-arm64"], "build/linux-arm64/serialcraft"),
        (MAC, &["--run"], "build/macos/SerialCraft.app/Contents/MacOS/serialcraft"),
    ] {
        let bench = Bench::new("fails");
        bench.write(kept, "the one before");
        let mut build = bench.command(machine, options);
        build.env("FAILING", "yes");
        let outcome = bench.outcome(build);
        assert_eq!((outcome.status, outcome.calls.len()), (Some(101), 1), "{options:?}: {} {:?}", outcome.told, outcome.calls);
        assert_eq!(bench.read(kept), "the one before", "{options:?}");
    }
}

#[test]
fn under_macos_the_application_holds_its_icon_and_its_version() {
    let bench = Bench::new("application");
    let app = "build/macos/SerialCraft.app";
    bench.write(&format!("{app}/Contents/left by an earlier build"), "");
    let outcome = bench.run(MAC, &["--run"]);
    outcome.made(&[BUILD, &format!("codesign --force --deep --sign - ./{app}"), &format!("open ./{app}")]);
    assert_eq!(outcome.told, format!("-> ./{app}\n"));
    assert!(!bench.folder.join(app).join("Contents/left by an earlier build").exists(), "made anew");
    assert_eq!(bench.read(&format!("{app}/Contents/MacOS/serialcraft")), program("this machine"));
    assert_eq!(bench.read(&format!("{app}/Contents/Resources/serialcraft.icns")), "the icon");
    let about = bench.read(&format!("{app}/Contents/Info.plist"));
    for key in ["CFBundleShortVersionString", "CFBundleVersion"] {
        assert!(about.contains(&format!("<key>{key}</key><string>1.2.3</string>")), "{key}: {about}");
    }
    assert!(!about.contains('@'), "{about}");
}

#[test]
fn installing_is_for_linux_and_taken_away_without_a_build() {
    let bench = Bench::new("install");
    for option in ["--install", "--uninstall"] {
        bench.run(MAC, &[option]).refused(1, "--install and --uninstall: under Linux only\n");
    }
    bench.run(LINUX, &["--uninstall"]).made(&["install.sh --uninstall"]);
    assert!(bench.folders().is_empty(), "{:?}", bench.folders());
    bench.run(LINUX, &["--install"]).made(&[BUILD, "lay-out.sh ./build/linux-x86/serialcraft ./target/install", "install.sh "]);
}

#[test]
fn the_program_built_is_the_one_started() {
    Bench::new("run").run(LINUX, &["--run"]).made(&[BUILD, "started: built for this machine"]);
}

#[test]
fn cargo_builds_in_the_folder_the_gate_names_unless_told_another() {
    let bench = Bench::new("folder");
    bench.built("named by the gate/release", "the gate's folder");
    let mut build = bench.command(LINUX, &[]);
    build.env_remove("CARGO_TARGET_DIR");
    bench.outcome(build).made(&[BUILD]);
    assert_eq!(bench.read("build/linux-x86/serialcraft"), program("the gate's folder"));
}
