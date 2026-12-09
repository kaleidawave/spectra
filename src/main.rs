use spectra::parsing::extract_tests;
use spectra::{RunConfiguration, run_tests_under_glob};
// use spectra::utilities::filter;
use spectra::runners;

use lahl::FromArgs;
use std::path::PathBuf;
use std::process::ExitCode;

fn info() {
    let version = option_env!("CARGO_PKG_VERSION").unwrap_or_default();
    let run_id: String = if let Some(run_id) = option_env!("GITHUB_RUN_ID") {
        format!(" (run: {run_id}")
    } else {
        String::new()
    };
    let last_commit: String = if let Some(commit) = option_env!("GIT_LAST_COMMIT") {
        let commit: &str = &commit[..7];
        format!(" (commit: {commit}")
    } else {
        String::new()
    };
    println!("spectra@{version}{last_commit}{run_id} (powered by 'simple-markdown-parser')");
}

#[derive(FromArgs)]
enum Spectra {
    /// Print information
    Info,
    /// Run tests
    Test(TestOptions),
    /// Compare
    Compare(TestOptions),
    /// List tests
    List {
        #[lahl(positional)]
        pattern: String,
        cases_with_splitter: Option<String>,
        as_json: bool,
        debug: bool,
        /// print markdown input. TODO temp
        trace: bool,
    },
    // InstallSpecificationTests Etc
}

#[derive(FromArgs)]
struct TestOptions {
    // TODO PathCollection
    #[lahl(positional)]
    pattern: String, // lahl::Bucket,
    config_file: Option<PathBuf>,
    /// Can simultaneously have `only` and `skip`
    only: Option<String>,
    /// Can simultaneously have `only` and `skip`. Skip applied first
    skip: Option<String>,
    /// TODO explain
    interactive: bool,
    /// Replaces `???` comment bodies with output.
    infill: bool,
    /// TODO explain
    dry_run: bool,
    /// print extra options
    trace: bool,
    /// runners. TODO should be one or `x=runner`. What about postfix --dry-run. This should not accept flags etc
    #[lahl(literal)]
    with: lahl::collections::TrailingArguments,
}

fn main() -> ExitCode {
    let command = match Spectra::from_env_args() {
        Ok(command) => command,
        Err(err) => {
            return err.print_with_exit_code();
        }
    };

    let compare = matches!(command, Spectra::Compare(_));

    match command {
        Spectra::Info => {
            info();
            ExitCode::SUCCESS
        }
        Spectra::Test(options) | Spectra::Compare(options) => {
            if compare {
                todo!();
                // let command_pattern = command.unwrap();
                // // command'S'
                // let command_pattern = runners::program::Commands::new(&command_pattern);

                // let result = run_tests_under_glob(
                //     &pattern,
                //     command_pattern,
                //     &run_configuration,
                //     config_file,
                // );
                // if result.is_ok() {
                //     Ok(())
                // } else {
                //     Err(ExitCode::FAILURE)
                // }
            } else {
                let mut runners = runners::Runners::default();

                let with = options.with.0;
                if with.len() == 1 {
                    let first = &with[0];
                    runners.add_default(runners::runner_from_string(first));
                } else {
                    for arg in with {
                        if let Some(after) = arg.strip_prefix("--")
                            && let Some((name, after)) = after.split_once('=')
                        {
                            runners.add(name.to_owned(), runners::runner_from_string(after));
                        } else {
                            panic!("expected --*name*=*command*");
                        }
                    }
                }

                let run_configuration = RunConfiguration {
                    interactive: options.interactive,
                    dry_run: options.dry_run,
                    infill: options.infill,
                    no_colors: false,               // options.no_colors,
                    filter: None,                   // options.filter,
                    skip_print_test_results: false, // options.skip_print_test_results,
                };

                let result = run_tests_under_glob(
                    &options.pattern,
                    runners,
                    &run_configuration,
                    options.config_file,
                    options.trace,
                );

                if result.is_ok() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
        }
        Spectra::List {
            pattern,
            debug,
            as_json,
            cases_with_splitter,
            trace,
        } => {
            // let mut pattern = None;
            // let mut debug = false;
            // let mut as_json = false;
            // let mut case_splitter = None;

            let mut count = 0;
            let mut files = 0;

            let mut json_buf: String = String::from("[");

            let paths = glob::glob(&pattern)
                .unwrap()
                .filter_map(Result::ok)
                .filter(|path| path.is_file());

            for path in paths {
                let content = std::fs::read_to_string(&path).unwrap();
                let input = extract_tests(&content, &spectra::Options::default(), trace)
                    .expect("TODO unwrap");
                if as_json {
                    for test in &input.tests {
                        if json_buf.len() > 1 {
                            json_buf.push(',');
                        }
                        // FUTURE json_builder_macro should support `Option`
                        // let transform = test.transform.as_option().map(|transform| format!("{:?}", test.transform));
                        let transform = format!("{:?}", test.transform);
                        // TODO
                        let expected = match test.expected {
                            spectra::Expected::Valid(spectra::utilities::TextWithSource(
                                ref inner,
                                _,
                            )) => format!("{inner}"),
                            spectra::Expected::Invalid(spectra::utilities::TextWithSource(
                                ref inner,
                                _,
                            )) => format!("{inner}"),
                        };
                        json_buf.push_str(&json_builder_macro::json! {
                            name: test.name,
                            case: test.case,
                            expected: expected,
                            transform: transform,
                            wildcard_lines: test.wildcard_lines,
                            merge_stderr: test.merge_stderr,
                            skip: test.skip,
                            runner_name: test.runner_name,
                        });
                    }
                } else {
                    if cases_with_splitter.is_none() {
                        println!("--- {path} ---", path = path.display());
                    }
                    for test in &input.tests {
                        if debug {
                            println!("{test:?}");
                        } else if let Some(ref splitter) = cases_with_splitter {
                            if count > 0 {
                                println!("{splitter}");
                            }
                            println!("{case}", case = test.case);
                        } else {
                            println!(
                                "{name}",
                                name = spectra::utilities::colour_test_name(&test.name)
                            );
                        }
                        count += 1;
                    }
                }
                files += 1;
            }

            if as_json {
                json_buf.push(']');
                println!("{json_buf}");
            } else {
                // TODO this is a mess
                if count > 0 && files > 0 {
                    let cs = if count == 1 { "" } else { "s" };
                    let fs = if files == 1 { "" } else { "s" };
                    eprintln!("found {count} test{cs} across {files} file{fs}");
                } else if files == 0 {
                    eprintln!("no files matched pattern");
                } else {
                    let fs = if files == 1 { "" } else { "s" };
                    eprintln!("no tests in {files} file{fs}");
                }
            }

            ExitCode::SUCCESS
        }
    }
}
