use std::fs;
use std::process::{Command, Output, Stdio};

fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_aoc-runner"))
        .args(arguments)
        .env_remove("sessionId")
        .env_remove("AOC_INPUT_DIR")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn fixture() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir(directory.path().join("2015")).unwrap();
    fs::write(
        directory.path().join("2015").join("day01.input.txt"),
        "()())\r\n",
    )
    .unwrap();
    directory
}

#[test]
fn cached_cli_runs_are_independent_of_working_directory() {
    let directory = fixture();
    let output = Command::new(env!("CARGO_BIN_EXE_aoc-runner"))
        .args(["--year", "2015", "--day", "1", "--original", "--offline"])
        .env("AOC_INPUT_DIR", directory.path())
        .env_remove("sessionId")
        .current_dir(directory.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let result = stdout
        .lines()
        .find(|line| line.trim_start().starts_with("2015 - 1 - Original"))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>();
    assert_eq!(&result[..7], ["2015", "-", "1", "-", "Original", "-1", "5"]);
    assert!(stdout.contains("Solve Time"));
    assert!(stdout.contains("Total"));
    assert!(!stdout.contains('\u{1b}'));
    assert!(output.stderr.is_empty());
}

#[test]
fn silent_mode_suppresses_success_but_not_errors() {
    let directory = fixture();
    let input_dir = directory.path().to_str().unwrap();
    let success = run(&[
        "-y",
        "2015",
        "-d",
        "1",
        "-f",
        "-s",
        "--offline",
        "--input-dir",
        input_dir,
    ]);
    assert!(success.status.success(), "{:?}", success.stderr);
    assert!(success.stdout.is_empty());
    assert!(success.stderr.is_empty());

    fs::write(
        directory.path().join("2015").join("day01.input.txt"),
        "invalid",
    )
    .unwrap();
    let failure = run(&[
        "-y",
        "2015",
        "-d",
        "1",
        "-s",
        "--offline",
        "--input-dir",
        input_dir,
    ]);
    assert!(!failure.status.success());
    assert!(failure.stdout.is_empty());
    assert!(
        String::from_utf8(failure.stderr)
            .unwrap()
            .contains("Expected")
    );
}

#[test]
fn list_filters_without_inputs_and_invalid_selectors_fail() {
    let listed = run(&["--list", "--year", "2015", "--fastest"]);
    assert!(listed.status.success());
    assert_eq!(
        String::from_utf8(listed.stdout).unwrap().trim(),
        "2015 day 01 Fastest"
    );

    for arguments in [
        vec!["-y", "2015", "-d", "1,2"],
        vec!["-y", "2026", "-d", "1", "-f"],
        vec!["-y", "2015", "-d", "0"],
        vec!["-y", "2015", "-d", "1", "-o", "-f"],
        vec!["-d", "1"],
    ] {
        let output = run(&arguments);
        assert!(!output.status.success(), "{arguments:?}");
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }

    let no_arguments = run(&[]);
    assert!(!no_arguments.status.success());
    assert!(
        String::from_utf8(no_arguments.stderr)
            .unwrap()
            .contains("requires a terminal")
    );
}
