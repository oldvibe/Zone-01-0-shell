use std::fs::*;
use std::path::Path;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::FileTypeExt;
use std::time::SystemTime;
use chrono::{DateTime, Local, Duration};
use users::{get_user_by_uid, get_group_by_gid};

// check if it a hidden dir ...
pub fn check_folder_and_file_name(entry: &DirEntry) -> bool {
    if let Some(name) = entry.file_name().to_str() {
        if name.trim().starts_with('.') {
            return false;
        }
        return true;
    } else {
        println!("--> there is error in check_folder_name...")
    }
    return false;
}

// check all the args ...
pub fn check_the_args(args : &[&str]) -> (String , bool, bool , bool , bool , Vec<String> , bool , Vec<String>) {

    let mut is_a = false;
    let mut is_f = false;
    let mut is_l = false;

    let mut is_simple_ls = false;

    let mut error_in_args = false;
    
    let mut dirs_for_ls: Vec<String> = Vec::new();

    let checker = args.into_iter().any(|s| s.is_empty() );

    let mut res: Vec<String> = Vec::new();

    let mut is_files: Vec<String> = Vec::new();

    if checker  || args.len() == 0{
        is_simple_ls = true;
        return ("nothing".to_string() , is_a , is_f , is_l, is_simple_ls , dirs_for_ls , error_in_args, is_files);
    }

    for v in args.into_iter() {
        if v.trim().is_empty() {
            continue;
        }
        if v.starts_with('/') {
            let path = Path::new(&v);
            let metadata = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(_) => {
                    error_in_args = true;
                    res.push(format!("ls: cannot access '{}': No such file or directory\n", v));
                    continue;
                }
            };
    
            let file_type = metadata.file_type();
    
            if file_type.is_dir() {
                dirs_for_ls.push(v.to_string());
            } else if file_type.is_file() {
                is_files.push(v.to_string());
            } else if file_type.is_char_device() {
                is_files.push(v.to_string());
            } else if file_type.is_block_device() {
                is_files.push(v.to_string());
            } else if file_type.is_socket() {
                is_files.push(v.to_string());
            } else if file_type.is_symlink() {
                is_files.push(v.to_string());
            } else if file_type.is_fifo() {
                is_files.push(v.to_string());
            } else {
                error_in_args = true;
                res.push(format!("ls: cannot access '{}': Unknown file type\n", v));
            }

        } else if v.starts_with('-') {
            let (is_a2, is_f2 , is_l2 , error) = check_one_arg(v);

            if !is_a && is_a2 {
                is_a = true;
            }

            if !is_f && is_f2 {
                is_f = true;
            }

            if !is_l && is_l2 {
                is_l = true;
            }

            if error {
                return (format!("ls: invalid option {}" , v ) , is_a , is_f , is_l, is_simple_ls , dirs_for_ls , error_in_args, is_files);
            }

        } else {
            let path = Path::new(&v);
            let metadata = match fs::symlink_metadata(&path) {
                Ok(m) => m,
                Err(_) => {
                    error_in_args = true;
                    res.push(format!("ls: cannot access '{}': No such file or directory\n", v));
                    continue;
                }
            };
    
            let file_type = metadata.file_type();


             if file_type.is_dir() {
                dirs_for_ls.push(v.to_string());
            } else if file_type.is_file() {
                is_files.push(v.to_string());
            } else if file_type.is_char_device() {
                is_files.push(v.to_string());
            } else if file_type.is_block_device() {
                is_files.push(v.to_string());
            } else if file_type.is_socket() {
                is_files.push(v.to_string());
            } else if file_type.is_symlink() {
                is_files.push(v.to_string());
            } else if file_type.is_fifo() {
                is_files.push(v.to_string());
            }else {
                error_in_args = true;
                res.push(format!("ls: cannot access '{}': No such file or directory\n" , v));
            }
        }
    }

    return (res.join("") , is_a , is_f , is_l, is_simple_ls , dirs_for_ls , error_in_args, is_files)
}

// check_one_arg if it good ... 
fn check_one_arg(arg: &str) -> (bool , bool , bool , bool) {
    let mut is_a = false;
    let mut is_f = false;
    let mut is_l = false;
    
    let mut error = false;
        
    for (i,v) in arg.chars().enumerate() {
        if i == 0 {
            continue;
        }

        if v != 'a' && v != 'F'  && v != 'l' {
            error = true;
            return (is_a , is_f , is_l , error);
        }

        if v == 'a' {
            is_a = true;
        } else if v == 'F' {
            is_f = true;
        } else if v == 'l' {
            is_l = true;
        }
    }
    return (is_a , is_f , is_l , error);
}


// get_info_for_working_dir ...
pub fn get_info_for_working_dir(dir: String , is_f: bool) -> Result<((String,  String , u64 , String , String , u64 , u32, u32, String , String , bool, String) , u64) , String> {
    let path = Path::new(&dir);
    let meta = match path.metadata() {
        Ok(m) => m,
        Err(e) => return Err(format!("error {} getting metadata for {:?}", e, path)),
    };
    let major: u32 = 0;
    let minor: u32  = 0;
    let  just_size = true;

    let file_type = if meta.is_dir() {
        "d"
    } else if meta.file_type().is_symlink() {
        "l"
    } else {
        "-"
    };
    
    let mode = meta.permissions().mode();
    
    let perms = format!(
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
    
    let nlink = meta.nlink();
    let uid = meta.uid();
    let gid = meta.gid();
    let user = get_user_by_uid(uid)
        .map(|u| u.name().to_string_lossy().into_owned())
        .unwrap_or(uid.to_string());
    let group = get_group_by_gid(gid)
        .map(|g| g.name().to_string_lossy().into_owned())
        .unwrap_or(gid.to_string());

    let size = meta.len();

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

    let tperms = format!("{}{}" , file_type, perms);
    if is_f {
        return Ok((("folder/".to_string(), tperms, nlink, user , group , size, major , minor , time_str, ".".to_string() , just_size, "".to_string()) , meta.blocks() ));
    } else {
        return Ok((("folder".to_string(), tperms, nlink, user , group , size, major , minor , time_str, ".".to_string() , just_size, "".to_string()) , meta.blocks()));
    }
}

// get_info_for_dir_parent ...
pub fn get_info_for_dir_parent(dir: String , is_f: bool) -> Result<((String ,  String , u64 , String , String , u64 , u32 , u32 , String , String , bool,String) , u64) , String> {
    
    let path = Path::new(&dir);
    let canonical = match fs::canonicalize(path) {
        Ok(p) => p,
        Err(e) => return Err(format!("error canonicalizing path {:?}: {}", path, e)),
    };
    
    let parent = canonical.parent().unwrap_or(&canonical);


    let meta = match fs::metadata(parent) {
            Ok(m) => m,
            Err(e) => return Err(format!("error {} getting metadata for {:?}", e, path)),
    };


    let major: u32 = 0;
    let minor: u32  = 0;
    let just_size = true;


        
    let file_type = if meta.is_dir() {
        "d"
    } else if meta.file_type().is_symlink() {
        "l"
    } else {
        "-"
    };
    
    let mode = meta.permissions().mode();
    
    let perms = format!(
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
    
    let nlink = meta.nlink();
    let uid = meta.uid();
    let gid = meta.gid();
    let user = get_user_by_uid(uid)
        .map(|u| u.name().to_string_lossy().into_owned())
        .unwrap_or(uid.to_string());
    let group = get_group_by_gid(gid)
        .map(|g| g.name().to_string_lossy().into_owned())
        .unwrap_or(gid.to_string());

    let size = meta.len();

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
    
    let tperms = format!("{}{}" , file_type, perms);
    if is_f {
       return Ok((("folder/".to_string(), tperms , nlink, user , group , size, major , minor , time_str, "..".to_string() , just_size, "".to_string()) , meta.blocks()));
    } else {
       return Ok((("folder".to_string(), tperms , nlink, user , group , size, major , minor , time_str, "..".to_string() , just_size, "".to_string()) , meta.blocks()))
    }
}


// get  major and minor ...
pub fn major_and_minor(path: &std::path::Path) -> Result<(u32, u32) , String> {
    let metadata = match fs::metadata(path){
        Ok(meta) => meta,
        Err(e) => return Err(format!("error: {}" , e)),
    };

    let file_type = metadata.file_type();

    if file_type.is_char_device() || file_type.is_block_device() {
       let rdev = metadata.rdev();
       let (major, minor) = (libc::major(rdev), libc::minor(rdev));
        return Ok((major, minor));
    }
    Ok((0, 0))
}