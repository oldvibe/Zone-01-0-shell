use crate::commands::ls::helpers::*;
use crate::commands::ls::ls_handler::*;
use std::env;
use crate::commands::ls::print_ls::*;
use std::io;

use std::io::{ErrorKind};

pub fn start(args: &[&str]) -> io::Result<()> {
    let (checked_res, is_a, is_f, is_l, _is_simple_ls, mut dirs_for_ls, error_in_args , is_files) = check_the_args(args);
    
    let mut res: Vec<String> = Vec::new();

    if checked_res != "nothing" {
        res.push(checked_res.clone().into());
    }
    
    if checked_res.contains("ls: invalid option") {
        return Err(io::Error::new(ErrorKind::Other, checked_res + "\n"));
    }

    // if !is_a && !is_f && !is_l && !is_simple_ls && dirs_for_ls.len() == 0 {
    //     res.push(checked_res.clone().into());
    // }

    let origine_dir: String;

    let cwd = match env::current_dir() {
        Ok(data) => data,
        Err(_) => {return Err(io::Error::new(ErrorKind::Other, "error to get current_dir in start.rs".to_string() + "\n"))},
    };

    if let Some(s) = cwd.to_str() {
        origine_dir = s.to_string();
    } else {
        return Err(io::Error::new(ErrorKind::Other, "Invalid UTF-8 in path\n"));
    }

    if dirs_for_ls.len() == 0 && error_in_args && is_files.is_empty() {
        print!("{}", res.join(""));
        return Ok(());
    }

    if dirs_for_ls.len() == 0 && is_files.is_empty() {
        dirs_for_ls.push(origine_dir);
    }

    

    if !is_files.is_empty() {
        if is_l {
            for v in is_files.clone() {
                let _ = match advanced_ls(is_a, is_f, v.to_string() , "folder") {
                    Ok(data) => res.push(data.trim().to_string()),
                    Err(e) => res.push(format!("{}" , e)),
                };
            }
        
        } else {
            res.push(is_files.join(" "));
            res.push("\n".to_string());
        }
        
    }

    if dirs_for_ls.len() != 0 {
        if !is_files.is_empty() {
            res.push("\n".to_string());
        }
        for (indx, i) in dirs_for_ls.iter().enumerate() {
            if dirs_for_ls.len() == 1 && error_in_args {
                res.push(format!("{}:\n" , i));
            }
            if dirs_for_ls.len() > 1 {
                res.push(format!("{}:\n" , i));
            }
            if is_l {
                let _ = match advanced_ls(is_a, is_f, i.to_string() , "folder") {
                    Ok(data) => res.push(data.trim().to_string()),
                    Err(e) => res.push(format!("{}" , e)),
                };

                if dirs_for_ls.len() > 1  && indx != dirs_for_ls.len() -1 {
                    res.push("\n".to_string());
                }

            } else {
                let _ = match simple_ls(is_a, is_f, i.to_string()) {
                    Ok(data) => res.push(data.trim().to_string()),
                    Err(e) => res.push(format!("{}" , e)),
                };

                if dirs_for_ls.len() > 1 && indx != dirs_for_ls.len() -1 {
                    res.push("\n".to_string());
                }

            }
            res.push("\n".to_string());
        }
    }


    let checker = res.clone().into_iter().all(|s| s.trim().is_empty() );
    if checker {
        return Ok(());
    }
    
    if res.is_empty()  || res.len() == 0 {
        return Ok(());
    } else {
        print!("{}" , res.join(""));
    }

    println!("{:?}",  res.join(""));
    Ok(())
}




/* 
pub fn advanced_ls_for_files(is_f: bool , file: String) ->  Result<(String,  String , u64 , String , String , u64 , u32 , u32, String , String , bool , String), String> {

    let path = Path::new(&file);
    let meta = match path.symlink_metadata() {
        Ok(m) => m,
        Err(e) => return Err(format!("error {} getting metadata for {:?}", e, path)),
    };

    let mut major: u32 = 0;
    let mut minor: u32  = 0;
    let ftype = meta.file_type();

    let mut name = file.clone();
    let mut link: String = String::new();


    let mut just_size = false;
     let mut ttype: String;

    let file_type = if ftype.is_symlink() {
            match fs::read_link(&path) {
                Ok(target) => link = target.to_string_lossy().into_owned(),
                Err(_) => link = "".to_string(),
            };
            ttype = "symlink".to_string();
            just_size = true;
            if !link.is_empty() {
                if let Ok(meta) = fs::metadata(&link) {
                    let file_type = meta.file_type();
                    if file_type.is_dir() {
                        link.push('/');
                    } else if file_type.is_file() && meta.permissions().mode() & 0o111 != 0 {
                        link.push('*');
                    } else if file_type.is_socket() {
                        link.push('=');
                    } else if file_type.is_fifo() {
                        link.push('|');
                    }
                }
            }
            "l"
        } else if ftype.is_char_device() {
            (major, minor) = match major_and_minor(&path) {
                Ok(res) => (res.0 , res.1),
                Err(e) => return Err(format!("error: {}" , e)),
            };

            ttype = "char_device".to_string();
            "c"
        } else if ftype.is_block_device() {
            (major, minor) = match major_and_minor(&path) {
                Ok(res) => (res.0 , res.1),
                Err(e) => return Err(format!("error: {}" , e)),
            };

            ttype = "block_device".to_string();
            "b"
        } else if ftype.is_fifo() {
            if is_f {
                name = format!("{}|", name);
            }
            ttype = "fifo".to_string();
            just_size = true;
            "p"
        } else if ftype.is_socket() {
             match fs::read_link(&path) {
                Ok(target) => link = target.to_string_lossy().into_owned(),
                Err(_) => link = "".to_string(),
            };
            if is_f {
                name = format!("{}", name);
            }
            ttype = "socket".to_string();
            just_size = true;
            if is_f && !link.is_empty() {
                if let Ok(meta) = fs::metadata(&link) {
                    let file_type = meta.file_type();
                    if file_type.is_dir() {
                        link.push('/');
                    } else if file_type.is_file() && meta.permissions().mode() & 0o111 != 0 {
                        link.push('*');
                    } else if file_type.is_socket() {
                        link.push('=');
                    } else if file_type.is_fifo() {
                        link.push('|');
                    }
                }
            }
            "s"
        } else {
            ttype = "regular_file".to_string();
            just_size = true;
            "-"
        };




        let mode = meta.permissions().mode();
        

       
        let mut perms = format!(
            "{}{}{}{}{}{}{}{}{}",
            if mode & 0o400 != 0 { "r" } else { "-" },
            if mode & 0o200 != 0 { "w" } else { "-" },
            if mode & 0o100 != 0 { "x" } else { "-" },
            if mode & 0o040 != 0 { "r" } else { "-" },
            if mode & 0o020 != 0 { "w" } else { "-" },
            if mode & 0o010 != 0 { "x" } else { "-" },
            if mode & 0o004 != 0 { "r" } else { "-" },
            if mode & 0o002 != 0 { "w" } else { "-" },
            if mode & 0o001 != 0 { "x" } else { "-" },
        );
        

        let sticky_bit = if mode & 0o1000 != 0 { 
                if mode & 0o001 != 0 { 't' } else { 'T' }
            } else {
                if mode & 0o001 != 0 { 'x' } else { '-' }
            };
        if sticky_bit == 't'   ||  sticky_bit == 'T'  {
            ttype = "there_t".to_string();
            if is_f {
                name = format!("{}/", name);
            }
        }

        perms.pop();

        perms.push(sticky_bit);
        
        let nlink = meta.nlink();

        let uid = meta.uid();
        let gid = meta.gid();
        let user = get_user_by_uid(uid)
            .map(|u| u.name().to_string_lossy().into_owned())
            .unwrap_or(uid.to_string());
        let group = get_group_by_gid(gid)
            .map(|g| g.name().to_string_lossy().into_owned())
            .unwrap_or(gid.to_string());


        let size: u64 = meta.len();
        
      
    let modified: SystemTime = match meta.modified() {
        Ok(modif) => modif,
        Err(e) => return Err(format!("error: {} error in meta.modified()", e)),
    };
    
    let datetime: DateTime<Local> = DateTime::<Local>::from(modified);
    
    let now = Local::now();

    let six_months = Duration::days(365 / 2);
    
    let time_str = if (now - datetime).abs() > six_months {
        datetime.format("%b %e  %Y").to_string()
    } else {
        datetime.format("%b %e %H:%M").to_string()
    };
               
        if file_type == "c" || file_type == "b" {
            let mut has_xattr = false;
            let mut has_acl = false;
        
            if let Ok(xattrs) = xattr::list(path) {
                for name in xattrs {
                    has_xattr = true;
                    if let Some(n) = name.to_str() {
                        if n == "system.posix_acl_access" || n == "system.posix_acl_default" {
                            has_acl = true;
                        }
                    }
                }
            }
        
            if has_acl {
                perms.push('+');
            } else if has_xattr {
                perms.push('.'); 
            }
        }

        let tperms = format!("{}{}" , file_type, perms);

        if ftype.is_char_device() || ftype.is_block_device() {
            just_size = false;
        }
    Ok((ttype , tperms, nlink, user , group , size, major , minor, time_str, name , just_size, link))
}
*/