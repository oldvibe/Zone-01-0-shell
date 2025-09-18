use colored::*;

#[derive(Debug)]
pub struct SizeData {
    size_perms: usize,
    size_nlink: usize,
    size_user: usize, 
    size_group: usize, 
    size_size: usize,
    size_major: usize,
    size_minor: usize,
    size_time_str: usize, 
    size_name: usize,
}

pub fn my_print(is_a: bool , mut res: Vec<(String, String, u64, String, String, u64, u32, u32, String, String, bool , String)>) -> Result<String, String> {
    if is_a {
        res.sort_by(|a, b| {
            a.9.trim_start_matches('.').to_ascii_lowercase()
                .cmp(&b.9.trim_start_matches('.').to_ascii_lowercase())
        });
    } else {
        res.sort_by(|a, b| {
            a.9.to_ascii_lowercase().cmp(&b.9.to_ascii_lowercase())
        });
    }

   let mut result_size = SizeData{
        size_perms:   0,
        size_nlink:   0,
        size_user:    0, 
        size_group:   0, 
        size_size:    0,
        size_major:   0,
        size_minor:   0,
        size_time_str:0, 
        size_name:    0,
    };


    for i in &res {
        if i.1.len() > result_size.size_perms {
            result_size.size_perms = i.1.len(); 
        }
        if i.2.to_string().len() > result_size.size_nlink {
            result_size.size_nlink = i.2.to_string().len(); 
        }
        if i.3.len() > result_size.size_user {
            result_size.size_user = i.3.len(); 
        }
        if i.4.len() > result_size.size_group {
            result_size.size_group = i.4.len(); 
        }
        if i.5.to_string().len() > result_size.size_size {
            result_size.size_size = i.5.to_string().len();
        }
        if i.6.to_string().len() > result_size.size_major {
            if i.10 {
                result_size.size_major = 0;
            } else {
                result_size.size_major = i.6.to_string().len();
            }
        }
        if i.7.to_string().len() > result_size.size_minor {
            if i.10 {
                result_size.size_minor = 0;
            } else {
                result_size.size_minor = i.7.to_string().len();
            }
        }
        if i.8.len() > result_size.size_time_str {
            result_size.size_time_str = i.8.len();
        }
        if i.9.len() > result_size.size_name {
            result_size.size_name = i.9.len();
        }
    }

    let mut result: Vec<String> = Vec::new();
    for (v,i) in &mut res.iter().enumerate() {
        if i.0 == "there_t" {
            let st =  format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = i.9.green().bold(),  size9 = result_size.size_name,
           );
           result.push(st);
        } else if  i.0 == "folder" {
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = i.9.blue().bold(),  size9 = result_size.size_name,
           );
           result.push(st);
        } else if i.0 == "folder/" {
            let new_name = format!("{}{}",i.9.blue().bold() , "/");
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                fsize = i.5,  size5 = result_size.size_size,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = new_name,  size9 = result_size.size_name,
    
            );
            result.push(st);
        } else if i.0 == "symlink" {
            let new_name: String;
            if i.11.len() > 0 {
                new_name = format!("{} -> {}",i.9.truecolor(30, 133, 174).bold(), i.11.yellow().bold());
            } else {
                new_name = format!("{}",i.9.truecolor(30, 133, 174).bold());
            }
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = new_name,  size9 = result_size.size_name,
            );
            result.push(st);
        } else if i.0 == "char_device" || i.0 == "block_device" {
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {major:<size6$} {minor:<size7$} {j:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                major = i.6,  size6 = result_size.size_major,
                minor = i.7,  size7 = result_size.size_minor,
                j = "",  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = i.9.yellow().bold(),  size9 = result_size.size_name,
           );
           result.push(st);
        } else if i.0 == "socket"  {
            let new_name: String;
            if i.11.len() > 0 {
                new_name = format!("{} -> {}",i.9.truecolor(30, 133, 174).bold(), i.11.yellow().bold());
            } else {
                new_name = format!("{}",i.9.truecolor(30, 133, 174).bold());
            }

            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = new_name ,  size9 = result_size.size_name,
           );
           result.push(st);
        } else if i.0 ==  "fifo" {
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = i.9.yellow().bold() ,  size9 = result_size.size_name,
           );
           result.push(st);
        } else if i.0 == "regular_file" {
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = i.9,  size9 = result_size.size_name,
            );
            result.push(st);
        } else if i.0 == "regular_file*" {
            let  new_name = format!("{}*" , i.9.green().bold());
            let st = format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {j:<size6$} {jj:<size7$} {fsize:>size5$} {time:<size8$} {name:<size9$}", 
                perms = i.1,  size1 = result_size.size_perms,
                nlink = i.2,  size2 = result_size.size_nlink,
                user  = i.3,  size3 = result_size.size_user,
                group = i.4,  size4 = result_size.size_group,
                j = "" ,      size6 = result_size.size_major,
                jj = "" ,      size7 = result_size.size_minor,
                fsize = i.5,  size5 = result_size.size_size,
                time  = i.8,  size8 = result_size.size_time_str,
                name  = new_name,  size9 = result_size.size_name,
           );
           result.push(st);   
        }

        if v != res.len() -1 {
            result.push("\n".to_string());
        }

    }
    Ok(result.join(""))
}
