pub mod parsing;
pub mod runners;
pub mod utilities;

use colored::Colorize as Colourise;
use runners::{Runner, Runners};
use utilities::{filter, is_equal_ignore_new_line_sequence, run_in_alternative_display};

use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub struct Test {
    /// a grouping for the test
    pub section: String,
    /// the exact name
    pub name: String,
    /// options / arguments passed to the type
    pub arguments: String,
    /// the actual case
    pub case: String,
    /// the expected output
    pub expected: Expected,
    /// has (skip) in title. We add it to the list of tests to make user aware
    pub skip: bool,
    /// whether to merge stderr stream into the expected test out
    pub merge_stderr: bool,
    /// whether to allow `?` in expected to match anything
    pub wildcard_lines: bool,
    /// a function to run the output through before equating with expected
    pub transform: options::TransformOutput,
    /// what to run the test under
    pub runner_name: String,
}

#[derive(Debug)]
pub enum Expected {
    Valid(utilities::TextWithSource),
    Invalid(utilities::TextWithSource),
}

impl Expected {
    pub fn new_valid(text: String, location: utilities::SliceRange) -> Self {
        Self::Valid(utilities::TextWithSource(text, location))
    }

    pub fn new_invalid(text: String, location: utilities::SliceRange) -> Self {
        Self::Invalid(utilities::TextWithSource(text, location))
    }

    pub fn is_infill(&self) -> bool {
        matches!(self, Self::Valid(utilities::TextWithSource(source, _)) if source == "???")
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Valid(utilities::TextWithSource(source, _)) if source == "")
    }

    pub fn as_valid(&self) -> Option<&str> {
        match self {
            Expected::Valid(utilities::TextWithSource(text, _)) => Some(text),
            Expected::Invalid(_) => None,
        }
    }

    pub fn as_invalid(&self) -> Option<&str> {
        match self {
            Expected::Invalid(utilities::TextWithSource(text, _)) => Some(text),
            Expected::Valid(_) => None,
        }
    }
}

#[derive(Default)]
pub struct RunConfiguration {
    pub interactive: bool,
    pub dry_run: bool,
    pub infill: bool,
    pub no_colors: bool,
    pub filter: Option<Box<dyn filter::Filter>>,
    pub skip_print_test_results: bool,
}

pub struct Tests {
    pub tests: Vec<Test>,
    /// This can be specified in the file, not just by the command
    pub include_runner: Option<Box<dyn Runner>>,
}

#[derive(Debug, Default, Clone)]
pub struct Options {
    // TODO per runner?
    pub merge_stderr: bool,
    pub parsing: ParseOptions,
    pub shell: ShellOptions,
    pub expected_runner: Option<String>,
}

#[derive(Debug, Default, Clone)]
pub struct ParseOptions {
    pub lists_as_expected: bool,
    pub wildcard_lines: bool,
    pub transform: options::TransformOutput,
    pub include_language_as_option: bool,
    pub individual_shell_tests: bool,
}

#[derive(Debug, Default, Clone)]
pub struct ShellOptions {
    pub default: Option<String>,
    pub aliases: Vec<ShellAlias>,
}

#[derive(Debug, Clone)]
pub struct ShellAlias {
    pub name: String,
    pub before: Option<String>,
    pub alias: String,
}

#[derive(Debug, Default)]
pub struct TestResults {
    pub count: usize,
    pub skipped: usize,
    /// name, comparison, stderr
    pub failures: Vec<(String, String, String)>,
    /// for infill
    pub changes: utilities::changes::Changes,
}

impl TestResults {
    pub fn append(&mut self, mut new: TestResults) {
        self.count += new.count;
        self.skipped += new.skipped;
        self.failures.append(&mut new.failures);
    }
}

static DOTS: &str = "........................................................";

pub fn run_tests(
    tests: &[Test],
    runners: &mut runners::Runners,
    configuration: &RunConfiguration,
) -> TestResults {
    let mut results = TestResults::default();

    // TODO needs transform
    let max_len: usize = tests
        .iter()
        .map(|test| test.name.len())
        .max()
        .unwrap_or_default();

    for test in tests {
        results.count += 1;

        let skip_test = test.skip
            || configuration
                .filter
                .as_ref()
                .is_some_and(|filter| filter.should_skip(&test.name));

        if skip_test {
            results.skipped += 1;
        }

        let name: std::borrow::Cow<'_, str> = utilities::colour_test_name(&test.name);
        let dots: &str = &DOTS[test.name.len()..max_len + 3];

        if configuration.dry_run {
            // TODO should dry run print debug out
            if !skip_test {
                let runner = runners.get(&test.runner_name).expect("no runner");

                let result = runner.run(test);
                if configuration.interactive {
                    let should_break = run_in_alternative_display(|| {
                        match result {
                            Ok((output, _debug)) => {
                                let output = test.transform.transform(output);
                                eprintln!("Test {name}\nrecieved:\n{output}");
                            }
                            Err(output) => {
                                eprintln!("Test {name}\nerrored: {output}");
                                if !output.ends_with('\n') {
                                    eprintln!();
                                }
                            }
                        }

                        let mut input = String::new();
                        io::stdin()
                            .read_line(&mut input)
                            .expect("Failed to read line");

                        matches!(input.as_str().trim(), "exit" | "e" | "quit" | "q")
                    });
                    if should_break {
                        break;
                    }
                } else {
                    match result {
                        Ok((output, _debug)) => {
                            let output = test.transform.transform(output);
                            eprintln!("Test {name}\nrecieved:\n{output}");
                        }
                        Err(output) => eprintln!("Test {name}\nerrored: {output}"),
                    }
                }
            }
        } else if configuration.infill && test.expected.is_infill() {
            if !skip_test {
                let runner = runners.get(&test.runner_name).expect("no runner");
                let result = runner.run(test);
                match result {
                    Ok((output, _debug)) => {
                        let Expected::Valid(utilities::TextWithSource(_, ref position)) =
                            test.expected
                        else {
                            unreachable!()
                        };
                        let mut output = test.transform.transform(output);
                        output.truncate(output.trim_end().len());
                        results.changes.push((position.clone(), output));
                        println!("test {name} {dots} {result}", result = "infilled".purple());
                    }
                    Err(output) => {
                        println!(
                            "test {name} {dots} {result} {output}",
                            result = "errored".red()
                        );
                    }
                }
            }
        } else if skip_test {
            if !configuration.skip_print_test_results {
                println!("test {name} {dots} {result}", result = "skipped".blue());
            }
        } else {
            let Some(runner) = runners.get(&test.runner_name) else {
                panic!(
                    "No runner named: {runner_name:?}",
                    runner_name = &test.runner_name
                );
            };
            let result = runner.run(test);
            let result: Result<(), (String, String)> = match result {
                Ok((output, debug)) => {
                    if let Expected::Valid(utilities::TextWithSource(ref expected, _)) =
                        test.expected
                    {
                        let output = test.transform.transform(output);
                        if is_equal_ignore_new_line_sequence(
                            &output,
                            &expected,
                            test.wildcard_lines,
                        ) {
                            Ok(())
                        } else {
                            let comparison =
                                pretty_assertions::StrComparison::new(&expected, &output)
                                    .to_string();
                            Err((comparison, debug))
                        }
                    } else {
                        Err((output, "Expected fail, got valid".to_owned()))
                    }
                }
                Err(err) => {
                    if let Expected::Invalid(utilities::TextWithSource(ref expected, _)) =
                        test.expected
                    {
                        // let err = test.transform.transform(err);
                        if is_equal_ignore_new_line_sequence(&err, &expected, test.wildcard_lines) {
                            Ok(())
                        } else {
                            let comparison =
                                pretty_assertions::StrComparison::new(&expected, &err).to_string();
                            Err((comparison, err))
                        }
                    } else {
                        Err((String::default(), err))
                    }
                }
            };

            if !configuration.skip_print_test_results {
                if result.is_ok() {
                    println!("test {name} {dots} {result}", result = "ok".green()); // "passed"?
                } else {
                    println!("test {name} {dots} {result}", result = "fail".red()); // "failed" ?
                }
            }

            if let Err((output, debug)) = result {
                results.failures.push((test.name.clone(), output, debug));
            }
        }
    }

    results
}

/// Including parsing and running options
pub fn run_tests_under_glob(
    pattern: &str,
    mut runners: Runners,
    configuration: &RunConfiguration,
    config_file: Option<PathBuf>,
    trace: bool,
) -> Result<(), usize> {
    let mut results = TestResults::default();

    let test_options = if let Some(config_file) = config_file {
        let file = std::fs::read_to_string(config_file).unwrap();
        parsing::parse_yaml_config(&file).expect("TODO cargo parsing")
    } else {
        Options::default()
    };

    if trace {
        dbg!(&test_options);
    }

    for alias in &test_options.shell.aliases {
        if let Some(ref before) = alias.before {
            use std::process::Command;

            let mut iter = crate::utilities::ArgumentIter::new(before);
            let name = iter.next().expect("no command name");

            let mut command = Command::new(&*name);
            command.args(iter.map(|arg| -> String { arg.into_owned() })); // TODO?
            let mut child = command.spawn().unwrap();
            // TODO hide stderr etc?
            let status = child.wait().unwrap();
            if !status.success() {
                eprintln!("Before step failed");
                return Err(0);
            }
        }
    }

    let paths = glob::glob(pattern)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|path| path.is_file());

    let now = std::time::Instant::now();

    for path in paths {
        let content = std::fs::read_to_string(&path).unwrap();
        let input =
            parsing::extract_tests(&content, &test_options, trace).expect("TODO cargo parsing");
        if let Some(runner) = input.include_runner {
            // TODO if existing
            let name = test_options.expected_runner.clone().unwrap_or_default();
            runners.add(name, runner);
        }
        let mut result = run_tests(&input.tests, &mut runners, configuration);
        if !result.changes.is_empty() {
            utilities::changes::apply_changes(
                &mut std::fs::File::create(path).unwrap(),
                &content,
                std::mem::take(&mut result.changes),
            );
        }
        results.append(result);
    }

    // runner.close();

    let elapsed = now.elapsed();
    if configuration.dry_run {
        Ok(())
    } else {
        let failures = results.failures.len();
        if !configuration.skip_print_test_results {
            print_test_results(results, configuration, elapsed);
        }
        if failures == 0 { Ok(()) } else { Err(failures) }
    }
}

/// Runs tests with runner and configuration, printing errors to stdout and stderr.
/// The output (should) mirror Rust's default test harness
///
/// # Errors
/// returns the number of failed tests
pub fn run_tests_under_content(
    content: &str,
    mut runners: Runners,
    configuration: &RunConfiguration,
) -> Result<(), usize> {
    let input =
        parsing::extract_tests(content, &Options::default(), false).expect("TODO cargo parsing");
    let count = input.tests.len();

    println!("\nrunning {count} tests");

    let now = std::time::Instant::now();

    let results = run_tests(&input.tests, &mut runners, configuration);
    let elapsed = now.elapsed();
    if configuration.dry_run {
        Ok(())
    } else {
        let failures = results.failures.len();
        if !configuration.skip_print_test_results {
            print_test_results(results, configuration, elapsed);
        }
        if failures == 0 { Ok(()) } else { Err(failures) }
    }
}

pub fn print_test_results(
    results: TestResults,
    configuration: &RunConfiguration,
    elapsed: std::time::Duration,
) {
    let TestResults {
        count,
        failures,
        skipped,
        changes: _,
    } = results;

    if !failures.is_empty() {
        eprintln!("\nfailures:\n");

        if configuration.interactive {
            run_in_alternative_display(|| {
                for (name, message, stdout) in &failures {
                    eprintln!("test {name} failed\n{message}\n{stdout}");

                    {
                        let mut input = String::new();
                        io::stdin()
                            .read_line(&mut input)
                            .expect("Failed to read line");

                        if let "exit" | "e" | "quit" | "q" = input.as_str().trim() {
                            break;
                        }
                    }
                }
            });
        } else {
            for (name, message, stdout) in &failures {
                eprintln!("test {name} failed\n{message}\n{stdout}");
            }
        }

        // TODO on single line?
        eprintln!("\nfailures:");
        for (name, ..) in &failures {
            eprintln!("\t{name}");
        }
    }

    let result = if failures.is_empty() { "ok" } else { "err" };
    let passed = count - (failures.len() + skipped);
    let failed = failures.len();

    // FUTURE will we support these?
    let ignored = 0;
    let measured = 0;
    let filtered_out = skipped;

    eprintln!(
        "\ntest result: {result}. {passed} passed; {failed} failed; {ignored} ignored; {measured} measured; {filtered_out} filtered out; finished in {elapsed:?}"
    );
}

pub mod options {
    #[derive(Debug, Default, Clone)]
    pub enum TransformOutput {
        #[default]
        None,
        Basic,
        Falsy,
    }

    impl TransformOutput {
        #[must_use]
        pub fn transform(&self, on: String) -> String {
            match self {
                Self::None => on,
                Self::Basic | Self::Falsy => {
                    let mut buf = String::new();
                    for line in on.lines() {
                        let tline = line.strip_suffix(',').unwrap_or(line);
                        // WIP
                        let skip = tline.ends_with("None")
                            || tline.ends_with("\"\"")
                            || tline.ends_with("[]")
                            || tline.ends_with("()")
                            || tline.ends_with("{}")
                            || {
                                if let Self::Falsy = self {
                                    tline.ends_with("false")
                                } else {
                                    false
                                }
                            };

                        /* || tline.ends_with("]") || tline.ends_with("}") || tline.ends_with(")"); */

                        if !skip {
                            if !buf.is_empty() {
                                buf.push('\n');
                            }
                            buf.push_str(line);
                        }
                    }
                    buf
                }
            }
        }

        #[must_use]
        pub fn as_option(self) -> Option<Self> {
            if let Self::None = self {
                None
            } else {
                Some(self)
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "Rust" fn parse_tests(on: &str) -> Result<String, String> {
    let input = parsing::extract_tests(on, &Options::default(), false);
    match input {
        Ok(input) => Ok(format!("{input:#?}", input = input.tests)),
        Err(err) => Err(format!("{err:?}")),
    }
}
