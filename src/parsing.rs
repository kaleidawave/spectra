use super::{Options, Test, Tests, options::TransformOutput};

use simple_markdown_parser::{CodeBlock, MarkdownElement, QuoteBlock, parse};
use simple_yaml_parser::{RootYAMLValue, YAMLKey, parse as parse_yaml};

pub type Unknown = Vec<String>;

pub(crate) fn parse_yaml_config(content: &str) -> Result<Options, Unknown> {
    let mut options = Options::default();
    let mut unknown = Vec::new();

    parse_yaml(&content, |keys, value| {
        // .clone()
        // todo!("none");
        // let mut runners: Vec<(String, ())> = Vec::new();
        let result = parse_yaml_keys(keys, value, &mut options, &mut None);
        if let Err(()) = result {
            //  {value:?}
            unknown.push(format!("unknown {keys:?}"));
        }
    })
    .expect("invalid file");

    if unknown.is_empty() {
        Ok(options)
    } else {
        Err(unknown)
    }
}

// TODO include_runner -> &mut Runners
fn parse_yaml_keys<'a>(
    all_keys: &[YAMLKey<'a>],
    value: RootYAMLValue<'a>,
    options: &mut Options,
    include_runner: &mut Option<Box<dyn super::Runner>>,
) -> Result<(), ()> {
    use YAMLKey::Slice;

    match all_keys {
        [Slice("runner"), Slice(name)] => {
            // TODO we could collect multiple for configuration
            if let RootYAMLValue::String(value) = value {
                *include_runner = Some(super::runners::runner_from_string(&value));
                options.expected_runner = Some(name.to_string());
                Ok(())
            } else {
                eprintln!("expected runner to be string");
                Err(())
            }
        }
        [Slice("runner")] => {
            if let RootYAMLValue::String(name) = value {
                options.expected_runner = Some(name.to_owned());
                Ok(())
            } else {
                eprintln!("expected runner to be string");
                Err(())
            }
        }
        [Slice("shell"), keys @ ..] => match keys {
            [Slice("default")] => {
                if let RootYAMLValue::String(name) = value {
                    options.shell.default = Some(name.to_owned());
                    Ok(())
                } else {
                    eprintln!("expected runner to be string");
                    Err(())
                }
            }
            [Slice("aliases"), Slice(r#for), keys @ ..] => {
                let idx: usize = if let Some(idx) = options
                    .shell
                    .aliases
                    .iter()
                    .position(|alias| alias.name == *r#for)
                {
                    idx
                } else {
                    let new = crate::ShellAlias {
                        name: r#for.to_owned().to_string(),
                        before: None,
                        alias: String::default(),
                    };
                    options.shell.aliases.push(new);
                    options.shell.aliases.len() - 1
                };
                let alias = options.shell.aliases.get_mut(idx).unwrap();
                match keys {
                    [Slice("before")] => {
                        if let RootYAMLValue::String(value) = value {
                            alias.before = Some(value.to_owned());
                            Ok(())
                        } else {
                            eprintln!("expected runner to be string");
                            Err(())
                        }
                    }
                    [Slice("alias")] => {
                        if let RootYAMLValue::String(value) = value {
                            alias.alias = value.to_owned();
                            Ok(())
                        } else {
                            eprintln!("expected runner to be string");
                            Err(())
                        }
                    }
                    _keys => {
                        eprintln!("Unknown {all_keys:?}");
                        Err(())
                    }
                }
            }
            _keys => {
                eprintln!("Unknown {all_keys:?}");
                Err(())
            }
        },
        [Slice("format"), keys @ ..] => {
            match keys {
                [Slice("include-language-as-option")] => {
                    options.parsing.include_language_as_option = true;
                    Ok(())
                }
                [Slice("transform")] => {
                    // removes lines that end in some substring
                    options.parsing.transform = match value {
                        // TODO RootYAMLValue::Null => TransformOutput::None,
                        RootYAMLValue::String("basic") => TransformOutput::Basic,
                        RootYAMLValue::String("falsy") => TransformOutput::Falsy,
                        value => {
                            panic!("unknown {value:?}. expected 'null', 'basic' or 'falsy'");
                        }
                    };
                    Ok(())
                }
                [Slice("wildcard-lines")] => {
                    // TODO
                    // removes lines that end in some substring
                    options.parsing.wildcard_lines = true;
                    Ok(())
                }
                [Slice("lists-as-expected")] => {
                    // TODO
                    options.parsing.lists_as_expected = true;
                    // if let RootYAMLValue::Boolean(value) = value {
                    // } else {
                    //     eprintln!("expected boolean");
                    // }
                    Ok(())
                }
                _keys => {
                    eprintln!("Unknown {all_keys:?}");
                    Err(())
                }
            }
        }
        [Slice("merge-stderr")] => {
            // TODO
            // removes lines that end in some substring
            options.merge_stderr = true;
            Ok(())
        }
        _keys => {
            eprintln!("Unknown {all_keys:?}");
            Err(())
        }
    }
}

pub type SpecificationError = simple_markdown_parser::MarkdownParseError<Unknown>;

#[must_use]
pub fn extract_tests(
    content: &str,
    parent_options: &Options,
    trace: bool,
) -> Result<Tests, SpecificationError> {
    let mut tests: Vec<Test> = Vec::new();

    // TODO
    let mut include_runner = None;

    let mut last_was_with = false;

    let mut in_block = 0;

    let mut file_options = Options::default();
    let mut test_options = Options::default();

    let mut section = String::new();
    let mut test_name = String::new();

    let mut test_language = String::new();
    let mut last_language = String::new();

    let mut test_case: String = String::new();
    let mut test_arguments: String = String::new();
    let mut test_expected: Option<super::Expected> = None;

    // Includes the heading level
    let mut skip_level: Option<u8> = None;

    // Default
    let runner_name = String::new();

    parse::<Unknown>(content, |element| {
        let mut is_with = false;

        // if trace {
        //     dbg!(element);
        // }

        // TODO
        // let _empty_blocks = false;

        let add_new = if let MarkdownElement::Heading { .. } = element {
            if test_expected.is_none() {
                test_case.clear();
                false
            } else {
                true
            }
        } else if let MarkdownElement::CodeBlock(_) = element {
            test_expected.is_some()
        } else {
            false
        };

        if add_new {
            let skip = skip_level.is_some();

            let name: String = if let MarkdownElement::Heading { .. } = element {
                let name = if in_block > 0 {
                    format!("{test_name} ({in_block})", in_block = in_block + 1)
                } else {
                    std::mem::take(&mut test_name)
                };
                in_block = 0;
                name
            } else if let MarkdownElement::CodeBlock(code) = element {
                if test_language == code.language {
                    in_block += 1;
                    format!("{test_name} ({in_block})")
                } else {
                    in_block = 0;
                    format!("{test_name} ({test_language})")
                }
            } else {
                std::mem::take(&mut test_name)
            };

            let wildcard_lines = parent_options.parsing.wildcard_lines
                || file_options.parsing.wildcard_lines
                || std::mem::take(&mut test_options.parsing.wildcard_lines);

            let merge_stderr = parent_options.merge_stderr
                || file_options.merge_stderr
                || std::mem::take(&mut test_options.merge_stderr);

            // TODO test options
            let transform = parent_options
                .parsing
                .transform
                .clone()
                .as_option()
                .unwrap_or(file_options.parsing.transform.clone());

            let test = Test {
                name,
                skip,
                section: section.clone(),
                arguments: std::mem::take(&mut test_arguments),
                case: std::mem::take(&mut test_case),
                expected: test_expected.take().unwrap(),
                wildcard_lines,
                merge_stderr,
                transform,
                runner_name: runner_name.clone(),
            };

            tests.push(test);
        }

        match element {
            MarkdownElement::Frontmatter(frontmatter) => {
                let result = frontmatter.parse_yaml(|keys, value| {
                    let result =
                        parse_yaml_keys(keys, value, &mut file_options, &mut include_runner);
                    if let Err(err) = result {
                        eprintln!("error parsing yaml {err:?}");
                    }
                });
                if let Err(err) = result {
                    eprintln!("error parsing yaml {err:?}");
                }
            }
            MarkdownElement::Heading { level, content } => {
                // TODO
                let (skip, heading): (bool, &str) =
                    if let Some(after) = content.0.trim_end().strip_suffix("(skip)") {
                        (true, after)
                    } else {
                        (false, &content.0)
                    };

                // Controls level of skip
                if let Some(current_skip_level) = skip_level {
                    if level <= current_skip_level {
                        skip_level = skip.then_some(level);
                    }
                } else if skip {
                    skip_level = Some(level);
                }

                let heading = heading.trim_end();

                if level >= 3 {
                    test_name = heading.to_owned(); //.no_decoration();
                } else {
                    section = heading.to_owned(); // .no_decoration();
                }
            }
            MarkdownElement::Paragraph(inner) => {
                if let Some(after) = inner.0.strip_prefix("With `")
                    && let Some(options) = after.strip_suffix('`')
                {
                    options.clone_into(&mut test_arguments);
                } else if let Some(inner) = inner.0.strip_prefix("Should ") {
                    if inner == "pass" {
                        test_expected = Some(super::Expected::new_valid(String::new(), 0..0));
                    } else if let Some(inner) = inner.strip_prefix("fail with `")
                        && let Some(inner) = inner.strip_suffix('`')
                    {
                        test_expected = Some(super::Expected::new_invalid(inner.to_owned(), 0..0));
                    } else {
                        panic!("{inner:?}");
                    }
                } else {
                    is_with = inner.0 == "With";
                }
            }
            MarkdownElement::List(list) => {
                let lists_as_expected = parent_options.parsing.lists_as_expected
                    || file_options.parsing.lists_as_expected;
                let should_add =
                    lists_as_expected && (!test_case.is_empty() && test_expected.is_none());
                if should_add {
                    let inner = &list.0.0;
                    let start = inner.as_ptr() as usize - content.as_ptr() as usize;
                    let position = start..(start + inner.len());
                    // TODO more efficient
                    let inner = inner.replace("\\<", "<").replace("\\\"", "\"");
                    test_expected = Some(super::Expected::new_valid(inner, position));
                }
            }
            MarkdownElement::CodeBlock(CodeBlock {
                raw_code, language, ..
            }) => {
                if !test_name.is_empty() {
                    // TODO transform if in quote?
                    let inner = raw_code;
                    if let "shell" | "zsh" | "bash" = language {
                        let individually = parent_options.parsing.individual_shell_tests
                            || file_options.parsing.individual_shell_tests;
                        let arguments = std::mem::take(&mut test_arguments);
                        if individually {
                            todo!()
                            // crate::runners::shell::parse_tests_individually(
                            //     &test_name,
                            //     raw_code,
                            //     skip_level.is_some(),
                            //     language,
                            //     arguments,
                            //     &mut tests,
                            // );
                        } else {
                            let test = crate::runners::shell::parse_test(
                                &test_name,
                                &section,
                                raw_code,
                                skip_level.is_some(),
                                language,
                                arguments,
                            );
                            tests.push(test);
                        }
                    } else {
                        if test_case.is_empty() {
                            use std::fmt::Write;

                            let include_language_as_option =
                                parent_options.parsing.include_language_as_option
                                    || file_options.parsing.include_language_as_option;
                            if include_language_as_option {
                                write!(&mut test_case, "{language} ").unwrap();
                            }

                            // TODO options here

                            write!(&mut test_case, "{raw_code}").unwrap();
                        } else if test_expected.is_none() {
                            last_language =
                                std::mem::replace(&mut test_language, language.to_owned());
                            let start = inner.as_ptr() as usize - content.as_ptr() as usize;
                            let position = start..(start + inner.len());
                            test_expected =
                                Some(super::Expected::new_valid(inner.to_owned(), position));
                        }
                    }
                }
            }
            MarkdownElement::Quote(QuoteBlock { inner, .. }) => {
                if inner.0.trim() == "> Merge `stderr` here" {
                    test_options.merge_stderr = true;
                }
            }
            _ => {}
        }

        last_was_with = is_with;
        Ok(())
    })?;

    if let Some(test_expected) = test_expected.take() {
        let skip = skip_level.is_some();

        let name = if in_block > 0 {
            in_block += 1;
            if last_language == test_language {
                format!("{test_name} ({in_block})")
            } else {
                format!("{test_name} ({test_language})")
            }
        } else {
            test_name
        };

        let wildcard_lines = parent_options.parsing.wildcard_lines
            || file_options.parsing.wildcard_lines
            || test_options.parsing.wildcard_lines;

        let merge_stderr =
            parent_options.merge_stderr || file_options.merge_stderr || test_options.merge_stderr;

        // TODO test options
        let transform = parent_options
            .parsing
            .transform
            .clone()
            .as_option()
            .unwrap_or(file_options.parsing.transform.clone());

        // TODO as macro
        let test = Test {
            name,
            skip,
            section: section.clone(),
            arguments: test_arguments,
            case: test_case,
            expected: test_expected,
            wildcard_lines,
            merge_stderr,
            transform,
            runner_name,
        };

        tests.push(test);
    } else if !test_case.is_empty() {
        eprintln!("no expected?");
    }

    Ok(Tests {
        tests,
        include_runner,
    })
}

#[cfg(test)]
mod tests {
    use super::extract_tests;

    #[test]
    fn names() {
        let specification_uppercase = extract_tests(
            include_str!("../include/specification.uppercase.md"),
            &Default::default(),
            true,
        )
        .unwrap();
        assert_eq!(specification_uppercase.tests.len(), 3);

        let specification_uppercase = extract_tests(
            include_str!("../include/specification.lists.md"),
            &Default::default(),
            true,
        )
        .unwrap();
        assert_eq!(specification_uppercase.tests.len(), 3);

        {
            static SPECIFICATION_OPTIONS: &str =
                include_str!("../include/specification.options.md");
            let items = extract_tests(SPECIFICATION_OPTIONS, &Default::default(), true).unwrap();
            assert_eq!(items.tests.len(), 2);
            assert!(items.tests[0].merge_stderr);
            assert!(!items.tests[1].merge_stderr);
        }
    }

    #[test]
    fn errors() {
        let source = "
## A
### B
```rust
one
```
### C
```rust
two
```
        "
        .trim();

        let items = extract_tests(source, &Default::default(), true).unwrap();
        assert_eq!(items.tests.len(), 0, "{tests:?}", tests = items.tests);
    }

    #[test]
    fn multiple_tests() {
        let source = "
## A
### B
```rust
one
```
```rust
ONE
```
```rust
two
```
```rust
TWO
```
        "
        .trim();

        let items = extract_tests(source, &Default::default(), true).unwrap();
        assert_eq!(items.tests.len(), 2);

        assert_eq!(items.tests[0].name, "B (1)");
        assert_eq!(items.tests[0].case, "one");
        assert_eq!(items.tests[0].expected.as_valid(), Some("ONE"));

        assert_eq!(items.tests[1].name, "B (2)");
        assert_eq!(items.tests[1].case, "two");
        assert_eq!(items.tests[1].expected.as_valid(), Some("TWO"));
    }
}
