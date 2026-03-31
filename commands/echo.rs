use std::io::{ self, Write };
pub fn echo(args: &[&str]) -> io::Result<()> {
    println!("{}", args.join(" "));
    io::stdout().flush()?;
    Ok(())
}
