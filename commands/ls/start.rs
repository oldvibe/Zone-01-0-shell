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

    let cwd = env::current_dir().unwrap();

    if let Some(s) = cwd.to_str() {
        origine_dir = s.to_string();
    } else {
        return Err(io::Error::new(ErrorKind::Other, checked_res + "\n"));
       // return Err("Invalid UTF-8 in path\n".into());
    }

    if dirs_for_ls.len() == 0 && error_in_args && is_files.is_empty() {
       // return Ok(res.join(""));
    }

    if dirs_for_ls.len() == 0 && is_files.is_empty() {
        dirs_for_ls.push(origine_dir);
    }



    if !is_files.is_empty() {
        if is_l {
            let mut result: Vec<(String,  String , u64 , String , String , u64 , u32 , u32, String , String , bool , String)> = Vec::new();
            for v in is_files.clone() {
                let _ = match advanced_ls_for_files(is_f , v.to_string()){
                    Ok(data) => result.push(data),
                    Err(e) => res.push(format!("{}" , e)),
                };
            }

            let data_from_print = match  my_print(is_a , result) {
                Ok(res) => res,
                Err(_) => todo!(),
              //  Err(e) => return Err(format!("error: {}" , e)),
            };
            res.push(data_from_print);
            res.push("\n".to_string());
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
                let _ = match advanced_ls(is_a, is_f, i.to_string()){
                    Ok(data) => res.push(data),
                    Err(e) => res.push(format!("{}" , e)),
                };

                if dirs_for_ls.len() > 1  && indx != dirs_for_ls.len() -1 {
                    res.push("\n".to_string());
                }

            } else {
                let _ = match simple_ls(is_a, is_f, i.to_string()) {
                    Ok(data) => res.push(data),
                    Err(e) => res.push(format!("{}" , e)),
                };

                if dirs_for_ls.len() > 1 && indx != dirs_for_ls.len() -1 {
                    res.push("\n".to_string());
                }

            }
            res.push("\n".to_string());
        }
    }
    print!("{}" , res.join(""));
    Ok(())
}
