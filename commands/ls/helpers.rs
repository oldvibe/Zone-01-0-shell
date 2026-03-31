use std::path::Path;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::os::unix::fs::FileTypeExt;

// check all the args ...
pub fn check_the_args(args : &[&str]) -> (String , bool, bool , bool , bool , Vec<String> , bool , Vec<String>) {
    let mut is_a = false;
    let mut is_f = false;
    let mut is_l = false;

    let mut is_simple_ls = false;

    let mut error_in_args = false;
    
    let mut dirs_for_ls: Vec<String> = Vec::new();

    let checker = args.into_iter().all(|s| s.is_empty() );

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

        if v.starts_with('-') {
            let mut error_option = false;
            for (i,v) in v.chars().enumerate() {
                if i == 0 {
                    continue;
                }
                if v != 'a' && v != 'F'  && v != 'l' {
                    error_option = true;
                }
                if v == 'a' {
                    is_a = true;
                } else if v == 'F' {
                    is_f = true;
                } else if v == 'l' {
                    is_l = true;
                }
            }
            if error_option {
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
            } else {
                is_files.push(v.to_string());
            }
        }
    }

    return (res.join("") , is_a , is_f , is_l, is_simple_ls , dirs_for_ls , error_in_args, is_files)
}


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


