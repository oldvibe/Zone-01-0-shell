use std::env;
use std::fs;
use std::io::{self, Error, ErrorKind};
use std::path::{PathBuf};

/// Change Directory (`cd`) implemented like Bash
pub fn cd(args: &[&str]) -> io::Result<()> {
    let target: PathBuf;

    if args.is_empty() {
        // cd → go to $HOME
        let home = env::var("HOME")
            .map_err(|_| Error::new(ErrorKind::NotFound, "cd: HOME not set"))?;
        target = PathBuf::from(home);
    } else {
        let arg = args[0];

        if arg == "-" {
            // cd - → go to $OLDPWD
            let oldpwd = env::var("OLDPWD")
                .map_err(|_| Error::new(ErrorKind::NotFound, "cd: OLDPWD not set"))?;
            target = PathBuf::from(oldpwd);
            println!("{}", target.display());
        } else if arg.starts_with("~") {
            target = expand_tilde(arg)?;
        } else {
            target = PathBuf::from(arg);
        }
    }

    // Check existence
    if !target.exists() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("cd: no such file or directory: {}", target.display()),
        ));
    }
    if !target.is_dir() {
        return Err(Error::new(
            ErrorKind::Other,
            format!("cd: not a directory: {}", target.display()),
        ));
    }

    // Update OLDPWD and PWD
    let old = env::current_dir()?;
    env::set_var("OLDPWD", old);
    env::set_current_dir(&target)?;
    env::set_var("PWD", &target);

    Ok(())
}

/// Expand ~ and ~user to absolute paths
fn expand_tilde(arg: &str) -> io::Result<PathBuf> {
    if arg == "~" {
        // ~ alone → HOME
        let home = env::var("HOME")
            .map_err(|_| Error::new(ErrorKind::NotFound, "cd: HOME not set"))?;
        return Ok(PathBuf::from(home));
    }

    if arg.starts_with("~/") {
        // ~/something → HOME/something
        let home = env::var("HOME")
            .map_err(|_| Error::new(ErrorKind::NotFound, "cd: HOME not set"))?;
        let mut path = PathBuf::from(home);
        path.push(&arg[2..]);
        return Ok(path);
    }

    if arg.starts_with("~") {
        // ~username → lookup in /etc/passwd
        let username = &arg[1..];
        if let Some(user_home) = get_user_home(username) {
            return Ok(PathBuf::from(user_home));
        } else {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("cd: no such user: {}", username),
            ));
        }
    }

    Ok(PathBuf::from(arg))
}

/// Get home directory of a given username from /etc/passwd
fn get_user_home(username: &str) -> Option<String> {
    if let Ok(passwd) = fs::read_to_string("/etc/passwd") {
        for line in passwd.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() >= 6 && parts[0] == username {
                return Some(parts[5].to_string());
            }
        }
    }
    None
}

