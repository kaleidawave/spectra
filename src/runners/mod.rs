pub mod compiled;
pub mod program;
pub mod shell;

pub trait Runner {
    /// Returns `Ok((*stdout*, *stderr*))`
    ///
    /// # Errors
    /// if test failed on runner, return a `Err` with some message about why it failed
    fn run(&mut self, test: &super::Test) -> Result<(String, String), String>;

    /// Cleanup
    fn close(&mut self) {}
}

pub fn runner_from_string(command: &str) -> Box<dyn Runner> {
    if let Some(after) = command.strip_prefix("rust:") {
        let (before, name) = after.rsplit_once("::").unwrap_or((after, "test"));
        let (path, example) = if let Some(example) = before.strip_prefix("examples/") {
            (".", Some(example))
        } else if let Some((path, example)) = before.rsplit_once("/examples/") {
            (path, Some(example))
        } else {
            (before, None)
        };
        let runner = compiled::rust::Rust::new(path, name, example).unwrap();
        Box::new(runner)
    } else if let Some(after) = command.strip_prefix("shell:") {
        Box::new(match after {
            "shell" => shell::ShellRunner::Shell,
            "zsh" => shell::ShellRunner::Zsh,
            "bash" => shell::ShellRunner::Bash,
            shell => panic!("unknown {shell:?}"),
        })
    } else {
        // This handles any sub-commands
        Box::new(program::Command::new(&command))
    }
}

// rust:
// stdin-stdout:
// shell:

pub struct Runners {
    others: std::collections::HashMap<String, Box<dyn Runner>>,
}

// TODO wip
impl Default for Runners {
    fn default() -> Self {
        let bash_shell: Box<dyn Runner> = Box::new(shell::ShellRunner::Bash);
        Self {
            others: std::collections::HashMap::from_iter([(
                String::from("shell:bash"),
                bash_shell,
            )]),
        }
    }
}

impl Runners {
    pub fn add_default(&mut self, runner: Box<dyn Runner>) {
        self.others.insert(String::new(), runner);
    }

    pub fn add(&mut self, other: String, runner: Box<dyn Runner>) {
        self.others.insert(other, runner);
    }

    // TODO better
    pub fn get(&mut self, name: &str) -> Option<&mut Box<dyn Runner>> {
        self.others.get_mut(name)
    }
}
