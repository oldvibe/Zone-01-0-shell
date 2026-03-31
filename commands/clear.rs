use std::io::{ self, Write };

pub fn clear(_args: &[&str]) -> io::Result<()> {
    print!("\x1B[2J\x1B[H\x1B[3J");
    io::stdout().flush()?;
    Ok(())
}
