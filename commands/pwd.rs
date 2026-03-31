use std::env;
use std::io::{ self, Write };

pub fn pwd(_args: &[&str]) -> io::Result<()> {
    println!("{}", env::current_dir()?.display());
    io::stdout().flush()?;
    Ok(())
}