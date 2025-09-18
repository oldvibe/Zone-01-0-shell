
pub mod cat;
pub mod cd;
pub mod cp;
pub mod help;
pub mod mkdir;
pub mod ls;
pub mod mv;
pub mod rm;

pub use cat::*;
pub use cd::*;
pub use cp::*;
pub use help::*;
pub use mkdir::*;
pub use mv::*;
pub use rm::*;


use std::io::{ self, Write };
use std::env;

pub fn echo(args: &[&str]) -> io::Result<()> {
    println!("{}", args.join(" "));
    io::stdout().flush()?;
    Ok(())
}

pub fn pwd(_args: &[&str]) -> io::Result<()> {
    println!("{}", env::current_dir()?.display());
    io::stdout().flush()?;
    Ok(())
}


pub fn clear(_args: &[&str]) -> io::Result<()> {
    print!("\x1B[2J\x1B[H\x1B[3J");
    io::stdout().flush()?;
    Ok(())
}
