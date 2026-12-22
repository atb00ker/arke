//! The journeys of `docs/product/requirements.md`, through the real program.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

fn arke(folder: &Path, arguments: &[&str]) -> Output {
    talk(folder, arguments, "")
}

fn talk(folder: &Path, arguments: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_arke"))
        .current_dir(folder)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("starts");
    // A program that fails early closes its input.
    let _ = child
        .stdin
        .take()
        .expect("input")
        .write_all(input.as_bytes());
    child.wait_with_output().expect("runs")
}

fn succeed(output: &Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout.clone()).expect("text")
}

fn fail(output: &Output, reason: &str) {
    assert!(!output.status.success(), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains(reason), "{message}");
}

fn start() -> TempDir {
    let folder = tempfile::tempdir().expect("folder");
    fs::write(folder.path().join("password"), "ocean-lamp-seven-gravel\n").expect("writes");
    fs::write(folder.path().join("wrong"), "ocean-lamp-seven-marble\n").expect("writes");
    fs::create_dir(folder.path().join("trip")).expect("creates");
    fs::write(folder.path().join("trip/plan.txt"), "Leave at noon").expect("writes");
    folder
}

#[test]
fn a_message_reaches_the_person_with_the_password() {
    let start = start();
    let folder = start.path();
    let protect = [
        "protect",
        "-",
        "--password-file",
        "password",
        "--effort",
        "faster",
    ];
    let shared = succeed(&talk(folder, &protect, "Meet me at noon"));
    assert!(!shared.contains("noon"));

    let open = ["open", "-", "--password-file", "password"];
    assert_eq!(succeed(&talk(folder, &open, &shared)), "Meet me at noon");
    let wrong = ["open", "-", "--password-file", "wrong"];
    fail(
        &talk(folder, &wrong, &shared),
        "This password does not open it",
    );
}

#[test]
fn a_folder_reaches_the_owner_of_a_lock() {
    let start = start();
    let folder = start.path();
    for name in ["sam.key", "eve.key"] {
        succeed(&arke(folder, &["key", "new", name, "--no-password"]));
    }
    succeed(&arke(
        folder,
        &["protect", "trip/", "--lock", "sam.key.pub"],
    ));
    fail(
        &arke(folder, &["open", "trip.age", "--key", "sam.key"]),
        "trip already exists",
    );
    fs::rename(folder.join("trip"), folder.join("original")).expect("renames");
    fail(&arke(folder, &["open", "trip.age"]), "A key file is needed");
    fail(
        &arke(folder, &["open", "trip.age", "--key", "eve.key"]),
        "This key file does not open it",
    );
    assert!(!folder.join("trip").exists());

    succeed(&arke(folder, &["open", "trip.age", "--key", "sam.key"]));
    let plan = fs::read_to_string(folder.join("trip/plan.txt")).expect("reads");
    assert_eq!(plan, "Leave at noon");
}

#[test]
fn a_key_file_with_a_password_needs_it() {
    let start = start();
    let folder = start.path();
    let new = ["key", "new", "sam.key", "--password-file", "password"];
    succeed(&arke(folder, &new));
    let secret = fs::read_to_string(folder.join("sam.key")).expect("reads");
    assert!(!secret.contains("SECRET-KEY"));

    let show = ["key", "show", "sam.key", "--password-file", "password"];
    let lock = succeed(&arke(folder, &show));
    let shared = fs::read_to_string(folder.join("sam.key.pub")).expect("reads");
    assert_eq!(lock, shared);
    let wrong = ["key", "show", "sam.key", "--password-file", "wrong"];
    fail(&arke(folder, &wrong), "This password does not open it");

    fail(&arke(folder, &new), "sam.key.pub");
    let kept = fs::read_to_string(folder.join("sam.key")).expect("reads");
    assert_eq!(kept, secret);
}

#[test]
fn a_signature_shows_who_signed_and_hides_nothing() {
    let start = start();
    let folder = start.path();
    for name in ["sam.sign", "eve.sign"] {
        succeed(&arke(
            folder,
            &["signing-key", "new", name, "--no-password"],
        ));
    }
    let plan = "trip/plan.txt";
    succeed(&arke(
        folder,
        &["sign", plan, "--key", "sam.sign", "--note", "2026-12-22"],
    ));
    assert_eq!(
        fs::read_to_string(folder.join(plan)).expect("reads"),
        "Leave at noon"
    );

    let check = ["check", plan, "--signer", "sam.sign.pub"];
    let output = arke(folder, &check);
    succeed(&output);
    assert!(String::from_utf8_lossy(&output.stderr).contains("2026-12-22"));
    fail(
        &arke(folder, &["check", plan, "--signer", "eve.sign.pub"]),
        "Someone else signed this",
    );
    fs::write(folder.join(plan), "Leave at one").expect("writes");
    fail(&arke(folder, &check), "changed after signing");
}

#[test]
fn a_weak_password_protects_nothing() {
    let start = start();
    let folder = start.path();
    fs::write(folder.join("weak"), "password1").expect("writes");
    fail(
        &arke(folder, &["protect", "trip", "--password-file", "weak"]),
        "too easy to guess",
    );
    assert!(!folder.join("trip.age").exists());
}
