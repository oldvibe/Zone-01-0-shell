use crate::commands::ls::helpers::*;
use colored::*;

use std::default;
use std::fs;
use std::io::Result;
use std::path::Path;
use crate::commands::ls::print_ls::*;


use std::fs::DirEntry;

use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::MetadataExt;
use std::time::SystemTime;
use std::os::unix::fs::FileTypeExt;
use chrono::{DateTime, Local, Duration};
use users::{get_user_by_uid, get_group_by_gid};

// handle ls for ls and ls -a -F ....
pub fn simple_ls(is_a: bool, is_f: bool, dir: String) -> std::result::Result<String, String> {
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
        Err(e) => return Err(format!("error to read from =>{} the error: {}" , dir , e)),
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

        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(e) => return Err(format!("error {} getting file_type for {:?}", e, entry.path())),
        };


         let name_file = match entry.file_name().into_string() {
            Ok(name) => name,
            Err(e) => return Err(format!(" err {:?} .. to get name of dir inside this => {}" ,e, dir)),
        };

        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(e) => return Err(format!("error {} getting metadata for {:?}", e, entry.path())),
        };
        
        if file_type.is_symlink() { 
            if is_f { 
                result.push(("symlink@", name_file.clone()))
            } else {
                result.push(("symlink", name_file.clone()))
            }
        } else if file_type.is_char_device() {
            result.push(("character device", name_file.clone()));
        } else  if file_type.is_block_device() {
            result.push(("character device",name_file.clone()));
        } else if file_type.is_fifo() {
            if is_f {
                result.push(("is_fifo|",name_file.clone()));
            } else {
                result.push(("is_fifo",name_file.clone()));
            }
        } else  if file_type.is_socket() {
            if is_f {
                result.push(("is_socket=",name_file.clone()));
            } else {
                result.push(("is_socket",name_file.clone()));
            }
        }
        if file_type.is_dir() {
            if is_f {
                result.push(("folder/",name_file.clone()));
            } else {
                result.push(("folder", name_file.clone()));
            } 
        } else if file_type.is_file() {
            let  tp =  if is_f  && meta.permissions().mode() & 0o111 != 0 {
                "file*"
            } else {
                "file"
            };
            result.push((tp , name_file));
        }
    }

    if result.is_empty() {
        return Ok("".into());
    }

    
    result.sort_by(|a, b| {
        a.1.trim_start_matches('.').to_ascii_lowercase()
            .cmp(&b.1.trim_start_matches('.').to_ascii_lowercase())
    });
 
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

#[derive(Debug, Clone)]
pub struct Long_Listing {
    pub ttype : String,
    pub tperms: String,
    pub nlink: u64,
    pub user: String,
    pub group: String,
    pub size: u64,
    pub major: u32,
    pub minor : u32,
    pub time_str: String,
    pub name: String,
    pub just_size: bool,
    pub link:String,
    
}


impl Long_Listing {
    pub fn new() -> Long_Listing {
        Long_Listing {
            ttype: String::new(),       
            tperms: String::new(),      
            nlink: 0,
            user: String::new(),        
            group: String::new(),       
            size: 0,                    
            major: 0,                   
            minor: 0,                   
            time_str: String::new(),    
            name: String::new(),        
            just_size: false,  
            link: String::new(),
        }
    }

    pub fn get_data(self, dir: &Path, is_f: bool) -> std::result::Result< (Long_Listing , u64 ) , String>  {

        let mut data = Long_Listing::new();

        let meta = match dir.metadata() {
            Ok(m) => m,
            Err(e) => return Err(format!("error {} getting metadata for {:?}", e, dir)),
        };

       let mut name = match dir.file_name() {
            Some(nstr) => nstr.to_string_lossy().to_string(),
            None => String::from(""),
        };

        
        let ftype = meta.file_type();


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
            match fs::read_link(dir) {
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
            (data.major, data.minor) = match major_and_minor(dir) {
                Ok(res) => (res.0 , res.1),
                Err(e) => return Err(format!("error: {}" , e)),
            };

            ttype = "char_device".to_string();
            "c"
        } else if ftype.is_block_device() {
            (data.major, data.minor) = match major_and_minor(dir) {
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
        
        data.nlink = meta.nlink();

        let uid = meta.uid();
        let gid = meta.gid();
        data.user = get_user_by_uid(uid)
            .map(|u| u.name().to_string_lossy().into_owned())
            .unwrap_or(uid.to_string());
        data.group = get_group_by_gid(gid)
            .map(|g| g.name().to_string_lossy().into_owned())
            .unwrap_or(gid.to_string());


        data.size = meta.len();
    
        let modified: SystemTime = meta.modified().unwrap();
        let mut datetime: DateTime<Local> = DateTime::<Local>::from(modified);
        datetime = datetime + Duration::hours(1);
        
        let now = Local::now();
        let six_months_ago = now - Duration::days(183);
        data.time_str = if datetime < six_months_ago || datetime > now {
            datetime.format("%b %d  %Y").to_string()
        } else {
            datetime.format("%b %d %H:%M").to_string()
        };
               
               
        if file_type == "c" || file_type == "b" {
            let mut has_xattr = false;
            let mut has_acl = false;
        
            if let Ok(xattrs) = xattr::list(dir) {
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

        data.tperms = format!("{}{}" , file_type, perms);

        if ftype.is_char_device() || ftype.is_block_device() {
            just_size = false;
        }

        data.just_size = just_size;
        data.ttype = ttype;
        data.name = name;
        
        Ok((data, meta.blocks()))
    }
}


pub fn advanced_ls(is_a: bool, is_f: bool, dir: String , thetype: &str) -> std::result::Result<String, String> {
 
    
    let mut result: Vec<Long_Listing> = Vec::new();
    let mut total = 0;

    let data = Long_Listing::new();

    if is_a {
        let path = Path::new(&dir);
        let (d , n) = data.clone().get_data(path , is_f)?;
        result.push(d);
        total += n;

        let canonical = match fs::canonicalize(path) {
            Ok(p) => p,
            Err(e) => return Err(format!("error canonicalizing path {:?}: {}", path, e)),
        };
        
        let parent = canonical.parent().unwrap_or(&canonical);
        let (d , n) = data.clone().get_data(parent , is_f)?;

        result.push(d);
        total += n;

    }
    
    if thetype == "folder" {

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
            

            let (d , n) = data.clone().get_data(&entry.path() , is_f)?;
            result.push(d);
            total += n;
    
        }    
    } else {
        let path = Path::new(&dir);
        let (d , n) = data.clone().get_data(path , is_f)?;
        result.push(d);
        total += n;
    }

    if result.is_empty() {
        return Ok(format!("total {}\n" , 0));
    }

    let res = match  my_print(result) {
        Ok(res) => res,
        Err(e) => return Err(format!("error: {}" , e)),
    };
    
    Ok(format!("total {}\n" , total/2) + &res.trim())
}
