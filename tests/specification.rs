use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    println!();

    // TODO this assumes that itself is valid
    let output = Command::new("cargo")
        .arg("r")
        .arg("test")
        .arg("include/examples.md")
        .arg("with")
        .arg("rust:.::parse_tests")
        .status()
        .unwrap();

    if let Some(code) = output.code()
        && code != 0
    {
        return ExitCode::FAILURE;
    }

    let output = Command::new("cargo")
        .arg("r")
        .arg("test")
        .arg("include/shell.spec.md")
        .arg("with")
        .arg("shell:zsh")
        .status()
        .unwrap();

    if let Some(code) = output.code()
        && code != 0
    {
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
