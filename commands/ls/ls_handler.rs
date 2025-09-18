use crate::commands::ls::helpers::*;
use colored::*;

use std::fs;
use std::path::Path;
use crate::commands::ls::print_ls::*;

use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::MetadataExt;
use std::time::SystemTime;
use std::os::unix::fs::FileTypeExt;
use chrono::{DateTime, Local, Duration};
use users::{get_user_by_uid, get_group_by_gid};

// handle ls for ls and ls -a -F ....
pub fn simple_ls(is_a: bool, is_f: bool, dir: String) -> Result<String, String> {
    let mut result: Vec<(&str, String)> = Vec::new();
    if is_a {
        if is_f {
            result.push(("folder/", ".".to_string()));
            result.push(("folder/", "..".to_string()));
        } else {
            result.push(("folder", ".".to_string()));
            result.push(("folder", "..".to_string()));
        }
    }

    let entries = match fs::read_dir(&dir) {
        Ok(et) => et,
        Err(_) => return Err(dir),
    };


    for entry in entries {
        let entry = match entry {
            Ok(et) => et,
            Err(e) => return Err(format!("error {} while reading entry in dir {}", e, dir)),
        };
        
        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(e) => return Err(format!("error {} getting file_type for {:?}", e, entry.path())),
        };

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(e) => return Err(format!("error {} getting metadata for {:?}", e, entry.path())),
        };

        if is_f {
            if file_type.is_symlink() {
                result.push(("symlink@", entry.file_name().to_str().expect("REASON").to_string()))
            }
        } else {
            if file_type.is_symlink() {
                result.push(("symlink", entry.file_name().to_str().expect("REASON").to_string()))
            }
        }

        if !is_a {
            let help = check_folder_and_file_name(&entry);
            if !help {
                continue;
            }
        }

        if file_type.is_char_device() {
            result.push(("character device",entry.file_name().to_str().expect("REASON").to_string()));
        } else  if file_type.is_block_device() {
            result.push(("character device",entry.file_name().to_str().expect("REASON").to_string()));
        } else if file_type.is_fifo() {
            if is_f {
                result.push(("is_fifo|",entry.file_name().to_str().expect("REASON").to_string()));
            } else {
                result.push(("is_fifo",entry.file_name().to_str().expect("REASON").to_string()));
            }
        } else  if file_type.is_socket() {
            if is_f {
                result.push(("is_socket=",entry.file_name().to_str().expect("REASON").to_string()));
            } else {
                result.push(("is_socket",entry.file_name().to_str().expect("REASON").to_string()));
            }
        }
        if file_type.is_dir() {
            if is_f {
                result.push(("folder/",entry.file_name().to_str().expect("REASON").to_string()));
            } else {
                result.push(("folder", entry.file_name().to_str().expect("REASON").to_string()));
            } 
        } else if file_type.is_file() {
            if is_f {
                if meta.permissions().mode() & 0o111 != 0 { 
                    result.push(("file*", entry.file_name().to_str().expect("REASON").to_string()));
                } else {
                    result.push(("file",entry.file_name().to_str().expect("REASON").to_string()));
                }
            } else {
                result.push( ("file",entry.file_name().to_str().expect("REASON").to_string()));
            } 
        }
    }

    if result.is_empty() {
        return Ok("".into());
    }

    if is_a {
        result.sort_by(|a, b| {
            a.1.trim_start_matches('.').to_ascii_lowercase()
                .cmp(&b.1.trim_start_matches('.').to_ascii_lowercase())
        });
    } else {
        result.sort_by(|a, b| {
            a.1.to_ascii_lowercase().cmp(&b.1.to_ascii_lowercase())
        });
    }
    let mut count = 0;
    let mut res: Vec<String> = Vec::new();
    for (i, (g, h)) in result.clone().into_iter().enumerate() {
        match g {
            "character device" => {
                res.push(format!("{}", h.truecolor(160, 82, 45).bold()));
                count += 1;
            },
            "is_fifo|" => {
                res.push(format!("{}|", h.yellow().bold()));
                count += 1;
            },
            "is_fifo" => {
                res.push(format!("{}", h.yellow().bold()));
                count += 1;
            },

             "is_socket=" => {
                res.push(format!("{}=", h.purple().bold()));
                count += 1;
            },
            "is_socket" => {
                res.push(format!("{}", h.purple().bold()));
                count += 1;
            },

            "symlink" => {
                res.push(format!("{}", h.truecolor(0, 255, 255).bold()));
                count += 1;
            },
            "symlink@" => {
                res.push(format!("{}@", h.truecolor(0, 255, 255).bold()));
                count += 1;
            },
            "folder" => {
                res.push(format!("{}", h.blue().bold()));
                count += 1;
            },
            "folder/" => {
                res.push(format!("{}/", h.blue().bold()));
                count += 1;
            },
            "file" => {
                res.push(format!("{}", h));
                count += 1;
            },
            "file*" => {                
                res.push(format!("{}*", h));
                count += 1;
            },
            &_ => {}
        }

        if i == result.len() {
            break;
        }
        if count != 0 && count % 8 == 0 {
           res.push("\n".to_string());
           continue;
        }
        res.push("  ".to_string());
    }
    Ok(res.join("").trim().to_string())
}

pub fn advanced_ls(is_a: bool, is_f: bool, dir: String) -> Result<String, String> {
    let mut result: Vec<(String,  String , u64 , String , String , u64 , u32 , u32, String , String , bool , String)> = Vec::new();

    let mut total = 0;

    if is_a {
        let r1 = match get_info_for_working_dir(dir.clone(), is_f) {
            Ok(data) => data,
            Err(e) => return Err(format!("error {}",e)),
        };

        result.push(r1.0);
        total += r1.1;

        let r2 = match get_info_for_dir_parent(dir.clone() , is_f){
            Ok(data) => data,
            Err(e) => return Err(format!("error {}",e)),
        };
        result.push(r2.0);
        total += r2.1;
    }


    let entries = match fs::read_dir(&dir) {
        Ok(et) => et,
        Err(e) => return Err(format!("error {} err to get entries for the dir {}", e, dir)),
    };

    for entry in entries {
        
        let entry = match entry {
            Ok(et) => et,
            Err(e) => return Err(format!("error {} while reading entry in dir {}", e, dir)),
        };
        
        if !is_a {
            let help = check_folder_and_file_name(&entry);
            if !help {
                continue;
            }
        }

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(e) => return Err(format!("error {} getting metadata for {:?}", e, entry.path())),
        };

        let mut  name = entry.file_name().to_string_lossy().into_owned();

        total += meta.blocks();
        
      
        let ftype = meta.file_type();


        let mut major: u32 = 0;
        let mut minor: u32  = 0;
        let mut just_size = false;


        let mut ttype: String;
        
        let mut link: String = String::new();

        
        let file_type = if ftype.is_dir() {
            if is_f {
                ttype = "folder/".to_string();
            } else {
                ttype = "folder".to_string();
            }
            just_size = true;
            "d"
        } else if ftype.is_symlink() {
            match fs::read_link(&entry.path()) {
                Ok(target) => link = target.to_string_lossy().into_owned(),
                Err(_) => link = "".to_string(),
            };
            ttype = "symlink".to_string();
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
            "l"
        } else if ftype.is_char_device() {
            (major, minor) = match major_and_minor(&entry.path()) {
                Ok(res) => (res.0 , res.1),
                Err(e) => return Err(format!("error: {}" , e)),
            };

            ttype = "char_device".to_string();
            "c"
        } else if ftype.is_block_device() {
            (major, minor) = match major_and_minor(&entry.path()) {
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
            if is_f {
                name = format!("{}=", name);
            }
            ttype = "socket".to_string();
            just_size = true;
            "s"
        } else {
            if meta.permissions().mode() & 0o111 != 0 {
                ttype = "regular_file*".to_string();
            } else {
                ttype = "regular_file".to_string();
            }
            just_size = true;
            "-"
        };
    
        
        let mode = meta.permissions().mode();
        

       
        let mut perms = format!(
            "{}{}{}{}{}{}{}{}{}",
            if mode & 0o400 != 0 { "r" } else { "-" }, //  bitwise AND.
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
                if mode & 0o001 != 0 { 't' } else { 'T' } // sticky bit  
            } else {
                if mode & 0o001 != 0 { 'x' } else { '-' } // execute 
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
        
      
   
        
        let modified: SystemTime = meta.modified().unwrap();
        let mut datetime: DateTime<Local> = DateTime::<Local>::from(modified);
        datetime = datetime + Duration::hours(1);
        
        let now = Local::now();
        let six_months_ago = now - Duration::days(183);
        let time_str = if datetime < six_months_ago || datetime > now {
            datetime.format("%b %d  %Y").to_string()
        } else {
            datetime.format("%b %d %H:%M").to_string()
        };
               
        if file_type == "c" || file_type == "b" {
            let mut has_xattr = false;
            let mut has_acl = false;
        
            if let Ok(xattrs) = xattr::list(entry.path()) {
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

        result.push((ttype , tperms, nlink, user , group , size, major , minor, time_str, name , just_size, link));

    }

    if result.is_empty() {
        return Ok(format!("total {}\n" , total/2));
    }

    let res = match  my_print(is_a , result) {
        Ok(res) => res,
        Err(e) => return Err(format!("error: {}" , e)),
    };

    
    Ok(format!("total {}\n" , total/2) + &res.trim())
}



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