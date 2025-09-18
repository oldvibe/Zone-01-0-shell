mod commands;
use colored::Colorize;
use std::collections::HashMap;
use std::env;
use std::io::{self, Error, ErrorKind};
use rustyline::{error::ReadlineError, DefaultEditor};


type CommandFn = fn(&[&str]) -> io::Result<()>;

enum ParseResult {
    Complete(Vec<String>),
    Incomplete(String),
}

struct MiniShell {
    command_map: HashMap<&'static str, CommandFn>,
    should_exit: bool,
    rl: DefaultEditor,
    buffer: String, // stores multiline command
}

use commands::{ls::start};

impl MiniShell {
    fn new() -> Self {
        let mut command_map = HashMap::new();
        command_map.insert("rm", commands::rm as CommandFn);
        command_map.insert("mv", commands::mv as CommandFn);
        command_map.insert("mkdir", commands::mkdir as CommandFn);
        command_map.insert("ls", start as CommandFn);
        command_map.insert("cd", commands::cd as CommandFn);
        command_map.insert("pwd", commands::pwd as CommandFn);
        command_map.insert("cat", commands::cat as CommandFn);
        command_map.insert("cp", commands::cp as CommandFn);
        command_map.insert("echo", commands::echo as CommandFn);
        command_map.insert("clear", commands::clear as CommandFn);
        command_map.insert("help", commands::help as CommandFn);
        command_map.insert("exit", (|_| Ok(())) as CommandFn);

        Self {
            command_map,
            should_exit: false,
            rl: DefaultEditor::new().unwrap(),
            buffer: String::new(),
        }
    }

    fn run(&mut self) -> io::Result<()> {
        while !self.should_exit {
            if let Err(e) = self.run_prompt() {
                match e.kind() {
                    io::ErrorKind::UnexpectedEof => break,
                    _ => eprintln!("{}", format!("Error: {}", e).red()),
                }
            }
        }
        Ok(())
    }

    fn run_prompt(&mut self) -> io::Result<()> {
        let current_dir = env::var("PWD").unwrap_or_else(|_| "?".to_string());
        let prompt = if self.buffer.is_empty() {
            format!("[{}] $ ", current_dir.cyan().bold())
        } else if self.buffer.ends_with('\\') {
            "> ".to_string()
        } else if self.incomplete_quote() {
            if self.buffer.contains('\'') && !self.buffer.matches('\'').count() % 2 == 0 {
                "quote> ".to_string()
            } else {
                "dquote> ".to_string()
            }
        } else {
            "> ".to_string()
        };

        let input = match self.rl.readline(&prompt) {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                self.buffer.clear();
                return Ok(());
            }
            Err(ReadlineError::Eof) => {
                println!("exit");
                return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
            }
            Err(err) => return Err(io::Error::new(io::ErrorKind::Other, err)),
        };

        // rl.add_history
        // Handle backslash continuation
        if self.buffer.ends_with('\\') {
            self.buffer.pop();
            self.buffer.push_str(&input);
            self.buffer.push('\n');
            return Ok(());
        }

        self.buffer.push_str(&input);
        self.buffer.push('\n');

        match parse_command(&self.buffer) {
            ParseResult::Complete(args) => {
                self.buffer.clear();
                if args.is_empty() {
                    return Ok(());
                }
                self.dispatch(&args)
            }
            ParseResult::Incomplete(_) => Ok(()), // wait for more input
        }
    }

    fn incomplete_quote(&self) -> bool {
        let mut in_single = false;
        let mut in_double = false;
        for c in self.buffer.chars() {
            match c {
                '\'' if !in_double => in_single = !in_single,
                '"' if !in_single => in_double = !in_double,
                _ => {}
            }
        }
        in_single || in_double
    }

    fn dispatch(&mut self, args: &[String]) -> io::Result<()> {
        match args[0].as_str() {
            "exit" => {
                self.should_exit = true;
                Ok(())
            }
            cmd => match self.command_map.get(cmd) {
                Some(&func) => {
                    let slice: Vec<&str> = args[1..].iter().map(|s| s.as_str()).collect();
                    func(&slice)
                }
                None => Err(Error::new(
                    ErrorKind::NotFound,
                    format!(
                        "Command '{}' not found. Type 'help' for available commands.",
                        cmd
                    ),
                )),
            },
        }
    }
}

fn parse_command(input: &str) -> ParseResult {
    let mut args = Vec::new();
    let mut current = String::new();
    let mut chars = input.chars().peekable();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;

    while let Some(c) = chars.next() {
        if escaped {
            current.push(c);
            escaped = false;
            continue;
        }

        match c {
            '\\' if !in_single && !in_double => {
                if chars.peek().is_none() {
                    return ParseResult::Incomplete(current);
                }
                escaped = true;
            }
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            c if c.is_whitespace() && !in_single && !in_double => {
                if !current.is_empty() {
                    args.push(current.clone());
                    current.clear();
                }
            }
            _ => current.push(c),
        }
    }

    if in_single || in_double || escaped {
        return ParseResult::Incomplete(current);
    }

    if !current.is_empty() {
        args.push(current);
    }

    ParseResult::Complete(args)
}

fn main() -> io::Result<()> {
    if let Ok(cwd) = env::current_dir() {
        env::set_var("PWD", cwd);
    }

    MiniShell::new().run()?;
    println!("Exiting shell...");
    Ok(())
}
