//! The practices of `CONTRIBUTING.md` that a commit or a file can show: a commit starts with its
//! kind; a fix or a feature comes with a test, a fix with its mutation too; no test is taken away or
//! ignored in silence; no test draws at random without a seed; the CI runs actions pinned by their
//! commit, with their permissions declared.
//!
//! The commits after `SINCE` are held to them. An exception is said in the message of the commit, on
//! a line of its own, with its reason: `No-test: ...`, `No-mutation: ...`, `Tests-removed: ...`; for
//! a draw, by a comment on its line, `unseeded: ...`.
//!
//! The commits are read from the history: in a shallow clone, or in an archive of the sources, these
//! tests fail. A `commit-msg` hook can judge a commit before it exists:
//!
//!     RSC_COMMIT_MESSAGE=<file> cargo test --test practices -- --ignored
//!
//! Not seen: a test that proves nothing, a mutation that has nothing to do with the fix.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// The last commit made before these rules: those before it are not judged.
const SINCE: &str = "9a170d5";

/// What a commit starts with, between brackets.
const KINDS: [&str; 4] = ["FCT", "BUG", "FIX", "QA"];

const MUTATIONS: &str = "tests/mutations.toml";

/// The least length of a reason, in characters.
const REASON: usize = 10;

/// What draws at random without a seed, in Rust, Python, PowerShell and bash.
const UNSEEDED: [&str; 11] = [
    "thread_rng(",
    "rand::rng(",
    "rand::random",
    "from_os_rng(",
    "from_entropy(",
    "random.random(",
    "random.randint(",
    "random.choice(",
    "random.shuffle(",
    "Get-Random",
    "$RANDOM",
];

/// A commit: its message, the files it changes, and its patch without context.
struct Commit {
    message: String,
    files: Vec<String>,
    patch: String,
}

/// What git answers in the repository. A git hook hands on where its repository and its index are:
/// they are followed only for the commit being made.
fn git(arguments: &[&str], from_the_hook: bool) -> Result<String, String> {
    let mut command = Command::new("git");
    command.args(["-c", "core.quotePath=false"]).args(arguments).current_dir(env!("CARGO_MANIFEST_DIR"));
    if !from_the_hook {
        command.env_remove("GIT_DIR").env_remove("GIT_INDEX_FILE").env_remove("GIT_WORK_TREE");
    }
    let output = command.output().map_err(|error| format!("git: {error}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!("git {}: {}", arguments.join(" "), String::from_utf8_lossy(&output.stderr).trim()))
    }
}

fn paths(listed: &str) -> Vec<String> {
    listed.split('\0').filter(|path| !path.is_empty()).map(str::to_owned).collect()
}

fn committed(name: &str) -> Commit {
    let show = |arguments: &[&str]| git(&[&["show"], arguments, &[name]].concat(), false).unwrap_or_else(|problem| panic!("{problem}"));
    Commit {
        message: show(&["-s", "--format=%B"]),
        files: paths(&show(&["--name-only", "--no-renames", "--format=", "-z"])),
        patch: show(&["--no-ext-diff", "--no-renames", "--no-color", "--format=", "-U0"]),
    }
}

/// Whether a file holds tests: under a folder `tests`, or named so.
fn is_test(name: &str) -> bool {
    name.starts_with("tests/") || name.contains("/tests/") || name.ends_with("/tests.rs")
}

fn is_code(name: &str) -> bool {
    [".rs", ".sh", ".ps1", ".py"].iter().any(|end| name.ends_with(end)) && !is_test(name)
}

/// Whether the message says this exception, with its reason.
fn excused(message: &str, name: &str) -> bool {
    message.lines().filter_map(|line| line.strip_prefix(name)?.strip_prefix(':')).any(|reason| reason.trim().chars().count() >= REASON)
}

/// The tests a patch adds and takes away, and those it ignores and wakes, in Rust. A test ignored as
/// it is written, one run by hand, weakens nothing.
#[derive(Default)]
struct Tests {
    added: usize,
    removed: usize,
    ignored: usize,
    woken: usize,
}

fn tests_of(patch: &str) -> Tests {
    let mut tests = Tests::default();
    let mut before = "";
    for line in patch.lines() {
        let said = line.get(1..).unwrap_or_default().trim_start();
        let (test, ignore) = (said.starts_with("#[test]"), said.starts_with("#[ignore"));
        if line.starts_with('+') {
            tests.added += usize::from(test);
            tests.ignored += usize::from(ignore && before != "+#[test]");
        } else if line.starts_with('-') {
            tests.removed += usize::from(test);
            tests.woken += usize::from(ignore && before != "-#[test]");
        }
        before = if test { if line.starts_with('+') { "+#[test]" } else { "-#[test]" } } else { "" };
    }
    tests
}

/// What a commit lacks, one text each.
fn lacks(commit: &Commit) -> Vec<String> {
    let Commit { message, files, patch } = commit;
    let subject = message.lines().next().unwrap_or_default();
    let kind = KINDS.into_iter().find(|kind| subject.strip_prefix(&format!("[{kind}] ")).is_some_and(|rest| !rest.trim().is_empty()));
    let code = files.iter().any(|name| is_code(name));
    let fix = matches!(kind, Some("FIX" | "BUG"));
    let tests = tests_of(patch);

    let mut lacks = Vec::new();
    if kind.is_none() {
        lacks.push(format!("its subject starts with none of [{}]", KINDS.join("], [")));
    }
    // The list of mutations is no test; a test may be written in the file of its code.
    let tested = tests.added > 0 || files.iter().any(|name| is_test(name) && name != MUTATIONS);
    if code && (fix || kind == Some("FCT")) && !tested && !excused(message, "No-test") {
        lacks.push("it changes code and no test (No-test: <reason>)".to_owned());
    }
    if code && fix && !files.iter().any(|name| name == MUTATIONS) && !excused(message, "No-mutation") {
        lacks.push(format!("it fixes code and leaves {MUTATIONS} as it is (No-mutation: <reason>)"));
    }
    let (fewer, ignored) = (tests.removed.saturating_sub(tests.added), tests.ignored.saturating_sub(tests.woken));
    if fewer + ignored > 0 && !excused(message, "Tests-removed") {
        lacks.push(format!("{fewer} test(s) fewer, {ignored} more ignored (Tests-removed: <reason>)"));
    }
    lacks
}

#[test]
fn the_commits_hold_the_practices() {
    if let Err(problem) = git(&["merge-base", "--is-ancestor", SINCE, "HEAD"], false) {
        panic!("{SINCE} is not in the history read, a shallow clone needs `git fetch --unshallow`: {problem}");
    }
    let names = git(&["rev-list", "--no-merges", "--reverse", &format!("{SINCE}..HEAD")], false).unwrap_or_else(|problem| panic!("{problem}"));
    let found: Vec<String> =
        names.lines().flat_map(|name| lacks(&committed(name)).into_iter().map(move |lack| format!("commit {}: {lack}", &name[..7]))).collect();
    assert!(found.is_empty(), "{}", found.join("\n"));

    // Commits made before the rules, which lack something, are found out: the history is read.
    let of = |name: &str| lacks(&committed(name)).join("\n");
    assert!(of("d5e6891").contains("no test") && of("d5e6891").contains(MUTATIONS), "a fix of build.sh alone: {}", of("d5e6891"));
    assert!(of("955fd3a").starts_with("5 test(s) fewer"), "a file of tests removed: {}", of("955fd3a"));
    assert_eq!(of("8a2538e"), "", "a fix with its test and its mutation");
}

/// The commit being made, from the file git wrote its message in and from the index.
#[test]
#[ignore = "run by a commit-msg hook: RSC_COMMIT_MESSAGE names the file of the message"]
fn the_commit_being_made_holds_the_practices() {
    let path = std::env::var("RSC_COMMIT_MESSAGE").expect("RSC_COMMIT_MESSAGE names the file of the message");
    let written = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&path)).unwrap_or_else(|error| panic!("{path}: {error}"));
    let index = |arguments: &[&str]| git(&[&["diff", "--cached", "--no-renames"], arguments].concat(), true).unwrap_or_else(|problem| panic!("{problem}"));
    let commit =
        Commit { message: message_kept(&written), files: paths(&index(&["--name-only", "-z"])), patch: index(&["--no-ext-diff", "--no-color", "-U0"]) };
    if !commit.message.starts_with("Merge ") {
        let lacks = lacks(&commit);
        assert!(lacks.is_empty(), "{}", lacks.join("\n"));
    }
}

/// What git keeps of a message being written: neither its comments nor, under `commit -v`, the patch
/// after its line of scissors.
fn message_kept(written: &str) -> String {
    let kept: Vec<&str> = written.lines().take_while(|line| !line.starts_with("# ---") || !line.contains(">8")).filter(|line| !line.starts_with('#')).collect();
    kept.join("\n").trim().to_owned()
}

/// The lines of a text that draw at random without a seed: not between quotes, nor with their reason.
fn unseeded(text: &str) -> Vec<usize> {
    let drawn = |line: &str| {
        let bare: String = line.replace("\\\"", "").split('"').step_by(2).collect();
        UNSEEDED.iter().any(|draw| bare.contains(draw))
    };
    let reason = |line: &str| line.split_once("unseeded:").is_some_and(|(_, reason)| reason.trim().chars().count() >= REASON);
    text.lines().enumerate().filter(|(_, line)| drawn(line) && !reason(line)).map(|(at, _)| at + 1).collect()
}

/// The actions of a workflow not pinned by the hash of a commit, and permissions not declared.
fn loose(text: &str) -> Vec<String> {
    let pinned = |action: &str| {
        let by_hash = |(_, hash): (&str, &str)| hash.len() == 40 && hash.chars().all(|c| c.is_ascii_hexdigit());
        action.starts_with("./") || action.split_once('@').is_some_and(by_hash)
    };
    let mut found: Vec<String> = text
        .lines()
        .filter_map(|line| line.trim_start().trim_start_matches("- ").strip_prefix("uses:")?.split_whitespace().next())
        .map(|action| action.trim_matches(['"', '\'']))
        .filter(|action| !pinned(action))
        .map(|action| format!("{action} is not pinned by its commit"))
        .collect();
    if !text.lines().any(|line| line.trim_start().starts_with("permissions:")) {
        found.push("no permissions declared".to_owned());
    }
    found
}

/// The files git lists, tracked, or new and not ignored, that `wanted` takes, with their text.
fn files(wanted: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let listed = git(&["ls-files", "--cached", "--others", "--exclude-standard", "-z"], false).unwrap_or_else(|problem| panic!("{problem}"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    paths(&listed)
        .into_iter()
        .filter(|name| wanted(name) && root.join(name).is_file())
        .map(|name| {
            let text = fs::read_to_string(root.join(&name)).unwrap_or_else(|error| panic!("{name}: {error}"));
            (name, text)
        })
        .collect()
}

#[test]
fn no_test_draws_without_a_seed() {
    let tests = files(|name| is_test(name) && [".rs", ".sh", ".ps1", ".py"].iter().any(|end| name.ends_with(end)));
    assert!(tests.iter().any(|(name, _)| name == "src/link/tests.rs"), "the tests are read");
    let found: Vec<String> = tests.iter().flat_map(|(name, text)| unseeded(text).into_iter().map(move |line| format!("{name}:{line}"))).collect();
    assert!(found.is_empty(), "draws without a seed: {}", found.join(", "));
}

#[test]
fn the_workflows_pin_their_actions_and_say_their_permissions() {
    let workflows = files(|name| name.starts_with(".github/workflows/"));
    assert!(workflows.iter().any(|(_, text)| text.contains("uses: actions/checkout@")), "the workflows are read");
    let found: Vec<String> = workflows.iter().flat_map(|(name, text)| loose(text).into_iter().map(move |problem| format!("{name}: {problem}"))).collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Each rule on commits and texts spoilt on purpose: it does not pass for nothing.
#[test]
fn what_is_spoilt_on_purpose_is_found_out() {
    let of = |message: &str, files: &[&str], patch: &str| {
        lacks(&Commit { message: message.to_owned(), files: files.iter().map(|name| (*name).to_owned()).collect(), patch: patch.to_owned() }).len()
    };
    let (code, test) = ("src/plot/mod.rs", "src/plot/tests.rs");
    // The kind of the commit.
    assert_eq!(of("[QA] Say it", &["README.md"], ""), 0);
    assert_eq!([of("Say it", &[], ""), of("[DOC] Say it", &[], ""), of("[QA]", &[], "")], [1, 1, 1]);
    // A feature needs a test, a fix its mutation too; a change of docs or of tests alone needs none.
    assert_eq!([of("[FCT] Do", &[code], ""), of("[FCT] Do", &[code, test], ""), of("[QA] Do", &[code], "")], [1, 0, 0]);
    assert_eq!([of("[FIX] Do", &[code], ""), of("[BUG] Do", &[code, test], ""), of("[FIX] Do", &[code, test, MUTATIONS], "")], [2, 1, 0]);
    assert_eq!([of("[FIX] Do", &["docs/guide.md"], ""), of("[FIX] Do", &[test], ""), of("[FIX] Do", &[code, MUTATIONS], "")], [0, 0, 1]);
    // A test written in the file of its code.
    assert_eq!(of("[FCT] Do", &[code], "+    #[test]\n+    fn it_does() {}"), 0);
    // An exception needs its reason.
    assert_eq!(of("[FIX] Do\n\nNo-test: the linter finds it\nNo-mutation: the linter finds it", &["build.sh"], ""), 0);
    assert_eq!(of("[FIX] Do\n\nNo-test:\nNo-mutation: none", &["build.sh"], ""), 2);
    // A test removed, moved, ignored, woken; one ignored as it is written.
    let weaker = |patch: &str| of("[QA] Do", &[test], patch);
    assert_eq!([weaker("-#[test]\n-fn a() {}"), weaker("-#[test]\n+#[test]"), weaker("+#[ignore = \"slow\"]"), weaker("-#[ignore]")], [1, 0, 1, 0]);
    assert_eq!(weaker("+#[test]\n+#[ignore = \"by hand\"]\n+fn a() {}"), 0);
    assert_eq!(of("[QA] Do\n\nTests-removed: they checked words only", &[test], "-#[test]"), 0);

    assert_eq!(message_kept("[QA] Do\n\nWhy.\n# On branch main\n# ------ >8 ------\ndiff --git"), "[QA] Do\n\nWhy.");

    assert_eq!(unseeded("let a = thread_rng();\nlet b = \"thread_rng()\";\nn=$RANDOM # unseeded: a name of its own\nseeded(7)"), [1]);

    let hash = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(loose(&format!("permissions:\n  - uses: a/b@{hash} # v1\n  - uses: ./mine")), Vec::<String>::new());
    assert_eq!(loose("  - uses: a/b@v1"), ["a/b@v1 is not pinned by its commit", "no permissions declared"]);
}
