use std::env;
mod parse_command;
use parse_command::parsing::*;
use parse_command::welcome::welcome;
mod commands;
fn main() {
    welcome();
    if let Ok(cwd) = env::current_dir() {
        env::set_var("PWD", cwd);
    }
    let _ =  MiniShell::new().run();
    println!("Exiting shell...");
    std::process::exit(0);
}
