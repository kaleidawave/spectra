pub enum ShellRunner {
    Shell,
    Zsh,
    Bash,
}

impl super::Runner for ShellRunner {
    fn run(&mut self, test: &crate::Test) -> Result<(String, String), String> {
        let name = match self {
            ShellRunner::Shell => "sh",
            ShellRunner::Zsh => "zsh",
            ShellRunner::Bash => "bash",
        };

        let mut command = std::process::Command::new(name);

        command.arg("-c");
        command.arg(test.case.trim());

        let output = command
            // .stderr(std::process::Stdio::inherit())
            // .current_dir(path)
            .output()
            .unwrap();

        // TODO combine under option

        let out = str::from_utf8(&output.stdout).unwrap();
        let err = str::from_utf8(&output.stderr).unwrap();
        Ok((out.trim().to_owned(), err.to_owned()))
    }
}

pub fn parse_tests_individually(
    _test_name: &str,
    _raw_code: &str,
    _skip: bool,
    _language: &str,
    _arguments: String,
    _tests: &mut Vec<crate::Test>,
) {
    todo!();
    // let mut multiple: Option<usize> = None;
    // // TODO move
    // for part in raw_code.split('>') {
    //     if let Some((command, result)) = part.split_once('\n') {
    //         let at_end = inner.as_ptr() as usize + inner.len()
    //             == result.as_ptr() as usize + result.len();

    //         if multiple.is_none() && !at_end {
    //             multiple = Some(1);
    //         }

    //         let inner = result;
    //         let start = inner.as_ptr() as usize - content.as_ptr() as usize;
    //         let position = start..(start + inner.len());
    //         let expected = TextWithSource(inner.to_owned(), position);

    //         let test = Test {
    //             name: if let Some(idx) = multiple {
    //                 format!("{test_name} ({idx})")
    //             } else {
    //                 test_name.to_owned()
    //             },
    //             skip: skip_level.is_some(),
    //             section: section.clone(),
    //             arguments: arguments.clone(),
    //             case: command.to_owned(),
    //             expected,
    //             // TODO
    //             wildcard_lines: Default::default(),
    //             merge_stderr: Default::default(),
    //             transform: Default::default(),
    //             // TODO temp
    //             // runner_name: String::new(),
    //             runner_name: format!("shell:{language}"),
    //         };

    //         tests.push(test);

    //         if let Some(ref mut multiple) = multiple {
    //             *multiple += 1;
    //         }
    //     } else if !part.is_empty() {
    //         eprintln!("no blank line between > in {part:?}");
    //     }
    // }
}

pub fn parse_test(
    test_name: &str,
    section: &str,
    raw_code: &str,
    skip: bool,
    language: &str,
    arguments: String,
) -> crate::Test {
    let mut case = String::new();
    let mut expected = String::new();
    let mut idx = 0;
    while idx < raw_code.len() {
        fn parse_command(after: &str) -> &str {
            for (idx, _) in after.match_indices("\n") {
                if !after[..idx].ends_with("\\") {
                    return &after[..=idx];
                }
            }
            after
        }

        idx += raw_code[idx..]
            .find(|c: char| !c.is_whitespace())
            .unwrap_or_default();
        let current = &raw_code[idx..];
        let Some(after) = current.strip_prefix("> ") else {
            panic!("expected start {current:?}");
        };
        idx += 2;
        let command: &str = parse_command(after);
        idx += command.len();
        let after = &raw_code[idx..];
        let piece = if after.starts_with(">") {
            ""
        } else {
            after.split_once("\n>").map_or(after, |(before, _)| before)
        };
        idx += piece.len();
        if !case.is_empty() {
            case.push_str("echo ---\n");
            expected.push_str("---\n");
        }
        case.push_str(command);
        expected.push_str(piece);
    }

    let expected = crate::Expected::new_valid(expected, 0..raw_code.len());
    crate::Test {
        name: test_name.to_owned(),
        skip,
        section: section.to_owned(),
        arguments,
        case,
        expected,
        // TODO
        wildcard_lines: Default::default(),
        merge_stderr: Default::default(),
        transform: Default::default(),
        runner_name: format!("shell:{language}"),
    }
}
