//! The gate itself, `scripts/verify.sh`, alone in a folder of its own with false tools as its whole
//! PATH: what it says and what it returns when a check fails, when a tool is missing or at another
//! version, when a search reads nothing. The cargo it finds is false as well: the gate under test
//! never starts these tests again.
//!
//! Linux and macOS only, as the false tools are scripts. Not seen: what the real tools find, the
//! list of files git gives, the Python that checks the mutations.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

/// The gate, read when the tests run, from the folder cargo runs them in: a text taken at build time
/// could be that of a mutated copy, built in the same folder.
static GATE: LazyLock<String> = LazyLock::new(|| fs::read_to_string("scripts/verify.sh").expect("the gate"));

/// The checks that call a tool, in the order of the gate, each with the start of the call it makes.
const CHECKS: [(&str, &str); 15] = [
    ("python lint", "ruff check"),
    ("shell lint", "shellcheck --norc"),
    ("powershell lint", "pwsh lint"),
    ("arduino lint", "clang-tidy --quiet"),
    ("rust format", "cargo fmt --check"),
    ("python format", "ruff format"),
    ("shell format", "shfmt -i"),
    ("powershell format", "pwsh format"),
    ("arduino format", "clang-format --style"),
    ("mutations", "python3 -I -"),
    ("clippy", "cargo clippy"),
    ("ratchet", "cargo test --locked --test ratchet"),
    ("practices", "cargo test --locked --test practices"),
    ("tests", "cargo test --locked --no-fail-fast"),
    ("advisories", "cargo audit"),
];

/// The checks that search the text of the files, before the others.
const SEARCHES: [&str; 6] = ["dashes", "invisible characters", "secrets", "machine paths", "tool mentions", "line ends"];

/// The files the false git gives, one of each kind; the first holds what the searches must find.
const FILES: [(&str, &str); 6] = [
    ("README.md", "caf\u{e9} glpat- ../ zetaSoftTeam\n"),
    ("main.rs", "fn main() {}\n"),
    ("tool.py", "pass\n"),
    ("tool.sh", "true\n"),
    ("tool.ps1", "exit\n"),
    ("board.ino", "void loop() {}\n"),
];

/// The programs of the system the gate reads the files with.
const REAL: [&str; 13] = ["awk", "bash", "cat", "cksum", "dirname", "grep", "head", "mkdir", "paste", "perl", "sed", "tr", "wc"];

/// One false tool for every name: it gives its version when asked for it, writes any other call
/// down, and fails on the call that starts with `$FAILING`. Cargo also writes down the folder it is
/// to build in.
const TOOL: &str = r#"#!/bin/sh
name=${0##*/}
call="$name $*"
case "$call" in
    "git ls-files"*) cat files; exit ;;
    *" --version" | pwsh*Get-Module*) cat "says/$name"; exit ;;
    "python3 -I -c"*) exit ;;
    pwsh*) call="pwsh $SERIALCRAFT_CHECK" ;;
esac
echo "$call" >>calls
[ "$name" = cargo ] && echo "$CARGO_TARGET_DIR" >>folders
[ -n "$FAILING" ] && case "$call" in "$FAILING"*) echo "what is wrong"; exit 1 ;; esac
case "$call" in
    "cargo test"*) echo "test result: ok. 3 passed; 0 failed; 1 ignored; 0 measured" ;;
    python3*) echo "2 of 2 apply" ;;
esac
exit 0
"#;

/// The version of a tool the gate asks for.
fn wanted(tool: &str) -> &'static str {
    GATE.lines().find_map(|line| line.strip_prefix(tool)?.strip_prefix("_version=")).unwrap_or_else(|| panic!("no version of {tool} in the gate"))
}

/// A folder with the gate, its files and its false tools; removed at the end.
struct Bench {
    folder: PathBuf,
}

/// What the gate said and did.
struct Outcome {
    status: Option<i32>,
    told: String,
    calls: String,
}

impl Bench {
    fn new(test: &str) -> Self {
        let folder = std::env::temp_dir().join("serialcraft-tests").join(format!("verify-{test}-{}", std::process::id()));
        if folder.exists() {
            fs::remove_dir_all(&folder).expect("what an earlier run left, removed");
        }
        for name in ["bin", "scripts", "says"] {
            fs::create_dir_all(folder.join(name)).expect("the folders of the bench");
        }
        let bench = Self { folder };
        bench.write("scripts/verify.sh", &GATE);
        bench.write("tool", TOOL);
        fs::set_permissions(bench.folder.join("tool"), fs::Permissions::from_mode(0o755)).expect("the false tool can be run");
        for (name, text) in FILES {
            bench.write(name, text);
        }
        bench.list(&FILES.map(|(name, _)| name));
        for name in REAL {
            let real = ["/usr/bin", "/bin"].iter().map(|place| Path::new(place).join(name)).find(|path| path.exists());
            symlink(real.unwrap_or_else(|| panic!("{name} is not on this system")), bench.folder.join("bin").join(name)).expect("a link");
        }
        for name in ["cargo", "cargo-audit", "clang-format", "clang-tidy", "git", "pwsh", "python3", "ruff", "rustfmt", "shellcheck", "shfmt"] {
            symlink(bench.folder.join("tool"), bench.folder.join("bin").join(name)).expect("a link");
        }
        for tool in ["ruff", "shellcheck", "shfmt", "pwsh", "rustfmt", "clang-tidy", "clang-format"] {
            bench.at_version(tool, wanted_by_the_gate(tool));
        }
        bench
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.folder.join(name), text).unwrap_or_else(|error| panic!("{name}: {error}"));
    }

    /// The files git gives.
    fn list(&self, names: &[&str]) {
        self.write("files", &format!("{}\n", names.join("\n")));
    }

    /// What a tool answers when it is asked for its version, in its own words.
    fn at_version(&self, tool: &str, version: &str) {
        let said = match tool {
            "shellcheck" => format!("ShellCheck\nversion: {version}\n"),
            "shfmt" => format!("v{version}\n"),
            "pwsh" => format!("{version}\n"),
            "clang-tidy" => format!("LLVM (http://llvm.org/):\n  LLVM version {version}\n"),
            "clang-format" => format!("clang-format version {version}\n"),
            _ => format!("{tool} {version}\n"),
        };
        self.write(&format!("says/{tool}"), &said);
    }

    fn without(&self, tool: &str) {
        fs::remove_file(self.folder.join("bin").join(tool)).expect("the tool was there");
    }

    /// Runs the gate: `failing` is the start of the call that fails, `must` the checks that may not
    /// be NOT RUN.
    fn run(&self, arguments: &[&str], failing: &str, must: &str) -> Outcome {
        self.outcome(self.gate(arguments, failing, must))
    }

    fn gate(&self, arguments: &[&str], failing: &str, must: &str) -> Command {
        let mut gate = Command::new(self.folder.join("bin/bash"));
        gate.arg("scripts/verify.sh")
            .args(arguments)
            .current_dir(&self.folder)
            .env_clear()
            .env("PATH", self.folder.join("bin"))
            .env("HOME", &self.folder)
            .env("FAILING", failing)
            .env("VERIFY_MUST", must)
            .stdin(Stdio::null());
        gate
    }

    fn outcome(&self, mut gate: Command) -> Outcome {
        self.write("calls", "");
        let output = gate.output().expect("the gate starts");
        Outcome {
            status: output.status.code(),
            told: String::from_utf8(output.stdout).expect("the gate speaks UTF-8"),
            calls: fs::read_to_string(self.folder.join("calls")).expect("the calls"),
        }
    }

    /// The one folder every cargo of the gate was told to build in; `named` is the one asked for.
    fn build_folder(&self, named: Option<&str>) -> String {
        self.write("folders", "");
        let mut gate = self.gate(&[], "", "");
        if let Some(named) = named {
            gate.env("CARGO_TARGET_DIR", named);
        }
        let outcome = self.outcome(gate);
        assert_eq!(outcome.status, Some(0), "{}", outcome.told);
        let folders = fs::read_to_string(self.folder.join("folders")).expect("the folders");
        let first = folders.lines().next().expect("cargo ran").to_owned();
        assert!(folders.lines().all(|folder| folder == first), "{folders}");
        first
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

/// The version the gate wants of a tool, by the name of the program.
fn wanted_by_the_gate(tool: &str) -> &'static str {
    match tool {
        "pwsh" => wanted("psscriptanalyzer"),
        "clang-tidy" | "clang-format" => wanted("llvm"),
        // The Rust in use, whatever it is.
        "rustfmt" => "1.2.3",
        _ => wanted(tool),
    }
}

impl Outcome {
    /// The checks told with this word, in their order.
    fn checks(&self, word: &str) -> Vec<&str> {
        self.told.lines().filter(|line| line.starts_with(word)).map(|line| line[9..30].trim_end()).collect()
    }

    fn line(&self, check: &str) -> &str {
        self.told.lines().find(|line| line.get(9..30).is_some_and(|name| name.trim_end() == check)).unwrap_or_else(|| panic!("no {check}: {}", self.told))
    }

    /// The gate failed on these checks, and on them alone; the others still ran.
    fn failed_on(&self, checks: &[&str]) {
        assert_eq!(self.checks("FAIL"), checks, "{}", self.told);
        assert_eq!(self.checks("PASS").len(), all().len() - checks.len(), "{}", self.told);
        assert_eq!((self.status, self.told.lines().last()), (Some(1), Some("verdict  FAIL")), "{checks:?}");
    }
}

/// Every check, in the order of the gate.
fn all() -> Vec<&'static str> {
    SEARCHES.into_iter().chain(CHECKS.map(|(name, _)| name)).collect()
}

#[test]
fn the_gate_runs_every_check_and_passes_when_they_all_do() {
    let outcome = Bench::new("passes").run(&[], "", &all().join(","));
    assert_eq!(outcome.checks("PASS"), all(), "{}", outcome.told);
    assert_eq!((outcome.status, outcome.told.lines().last()), (Some(0), Some("verdict  PASS")));
    let calls: Vec<&str> = outcome.calls.lines().filter(|line| CHECKS.iter().any(|(_, call)| line.starts_with(call))).collect();
    assert_eq!(calls.len(), CHECKS.len(), "{}", outcome.calls);
    for ((name, call), made) in CHECKS.iter().zip(calls) {
        assert!(made.starts_with(call), "{name}: {made}");
    }
    assert!(outcome.line("tests").ends_with("3 passed, 1 ignored"), "{}", outcome.told);
}

#[test]
fn a_check_that_fails_fails_the_gate_and_the_others_still_run() {
    let bench = Bench::new("fails");
    for (name, call) in CHECKS {
        bench.run(&[], call, "").failed_on(&[name]);
    }
}

/// What each search refuses, put in a file; written in pieces, as the gate reads this file too.
#[test]
fn a_search_refuses_what_it_looks_for() {
    let bench = Bench::new("searches");
    let refused = [
        ("dashes", "a \u{2013} b".to_owned()),
        ("invisible characters", "a\u{200b}b".to_owned()),
        ("secrets", ["gh", "p_", &"a".repeat(20)].concat()),
        ("machine paths", ["/Us", "ers/someone"].concat()),
        ("tool mentions", ["co-", "authored-by"].concat()),
        ("line ends", "a\r".to_owned()),
    ];
    assert_eq!(refused.each_ref().map(|(name, _)| *name), SEARCHES);
    for (name, text) in refused {
        bench.write("main.rs", &format!("\n{text}\n"));
        let outcome = bench.run(&[], "", "");
        outcome.failed_on(&[name]);
        assert!(outcome.line(name).ends_with("1 line(s): main.rs:2"), "{}", outcome.told);
    }
}

#[test]
fn a_search_that_reads_nothing_is_not_a_pass() {
    let bench = Bench::new("witness");
    bench.write("README.md", "nothing to find\n");
    let outcome = bench.run(&[], "", "");
    outcome.failed_on(&SEARCHES[..5]);
    for name in &SEARCHES[..5] {
        assert!(outcome.line(name).contains("witness not found"), "{}", outcome.told);
    }
}

/// The tools the gate names a version of; the Rust in use is taken as it is.
#[test]
fn a_tool_at_another_version_is_not_run() {
    for (tool, checks) in [
        ("ruff", ["python lint", "python format"].as_slice()),
        ("shellcheck", &["shell lint"]),
        ("shfmt", &["shell format"]),
        ("pwsh", &["powershell lint", "powershell format"]),
        ("clang-tidy", &["arduino lint"]),
        ("clang-format", &["arduino format"]),
    ] {
        let bench = Bench::new(&format!("version-{tool}"));
        bench.at_version(tool, "0.0.1");
        let outcome = bench.run(&[], "", "");
        assert_eq!(outcome.checks("NOT RUN"), checks, "{}", outcome.told);
        assert!(!outcome.calls.lines().any(|call| call.starts_with(tool)), "{tool} ran: {}", outcome.calls);
        assert_eq!(outcome.status, Some(0), "{}", outcome.told);
    }
}

#[test]
fn a_check_that_must_run_fails_when_its_tool_is_missing() {
    for (tool, check) in [("shellcheck", "shell lint"), ("cargo-audit", "advisories")] {
        let bench = Bench::new(&format!("missing-{tool}"));
        bench.without(tool);
        let outcome = bench.run(&[], "", "");
        assert_eq!((outcome.checks("NOT RUN"), outcome.status), (vec![check], Some(0)), "{}", outcome.told);
        let outcome = bench.run(&[], "", &format!("tests,{check}"));
        outcome.failed_on(&[check]);
        assert!(outcome.line(check).contains("must run here"), "{}", outcome.told);
    }
}

#[test]
fn the_searches_alone_build_nothing() {
    let outcome = Bench::new("search-only").run(&["--search-only"], "", "");
    assert_eq!(outcome.checks("NOT RUN"), ["clippy", "ratchet", "practices", "tests", "advisories"], "{}", outcome.told);
    let built: Vec<&str> = outcome.calls.lines().filter(|call| call.starts_with("cargo") && *call != "cargo fmt --check").collect();
    assert!(built.is_empty(), "{built:?}");
    assert_eq!(outcome.status, Some(0));
}

#[test]
fn a_gate_that_cannot_run_has_a_status_of_its_own() {
    let bench = Bench::new("cannot");
    let unknown = bench.run(&["--all"], "", "");
    bench.list(&["image.png"]);
    let nothing = bench.run(&[], "", "");
    bench.without("git");
    let no_git = bench.run(&[], "", "");
    for outcome in [unknown, nothing, no_git] {
        assert_eq!(outcome.status, Some(2), "{}", outcome.told);
        assert!(!outcome.told.contains("verdict"), "{}", outcome.told);
    }
}

/// Two copies that shared a folder ran each other's tests: the gate passed on a copy it had not read.
#[test]
fn each_copy_of_the_repository_builds_in_a_folder_of_its_own() {
    let (one, other) = (Bench::new("copy-one"), Bench::new("copy-other"));
    // Past the home, which each bench has of its own.
    let name = |bench: &Bench| {
        let folder = bench.build_folder(None);
        let home = bench.folder.to_str().expect("a path in UTF-8");
        folder.strip_prefix(home).unwrap_or_else(|| panic!("{folder} is not under {home}")).to_owned()
    };
    let first = name(&one);
    let number = first.strip_prefix("/.cache/serialcraft/target-").unwrap_or_else(|| panic!("{first}"));
    assert!(!number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()), "{first}");
    assert_eq!(name(&one), first, "the same copy keeps its folder");
    assert_ne!(name(&other), first, "another copy has another folder");
    assert_eq!(one.build_folder(Some("elsewhere")), "elsewhere", "the folder named is taken");
    // What build.sh asks the gate, whose checks do not run.
    let asked = one.run(&["--build-folder"], "", "");
    assert_eq!((asked.told.trim_end(), asked.calls.as_str()), (one.build_folder(None).as_str(), ""));
}
