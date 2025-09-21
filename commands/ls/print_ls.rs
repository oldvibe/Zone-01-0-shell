use colored::*;
use crate::commands::ls::ls_handler::Long_Listing;

#[derive(Debug)]
pub struct SizeData {
    pub size_perms: usize,
    pub size_nlink: usize,
    pub size_user: usize, 
    pub size_group: usize, 
    pub size_size: usize,
    pub size_major: usize,
    pub size_minor: usize,
    pub size_time_str: usize, 
    pub size_name: usize,
}

impl SizeData {
    pub fn new() -> SizeData {
        SizeData{
            size_perms:   0,
            size_nlink:   0,
            size_user:    0, 
            size_group:   0, 
            size_size:    0,
            size_major:   0,
            size_minor:   0,
            size_time_str:0, 
            size_name:    0,
        }
    }

    pub fn full_sizedata(&mut self , res: Vec<Long_Listing>) {
        for i in &res {
                if i.tperms.len() > self.size_perms {
                    self.size_perms = i.tperms.len(); 
                }
                if i.nlink.to_string().len() > self.size_nlink {
                    self.size_nlink = i.nlink.to_string().len(); 
                }
                if i.user.len() > self.size_user {
                    self.size_user = i.user.len(); 
                }
                if i.group.len() > self.size_group {
                    self.size_group = i.group.len(); 
                }
                if i.size.to_string().len() > self.size_size {
                    self.size_size = i.size.to_string().len();
                }
                if i.major.to_string().len() > self.size_major {
                    self.size_major = i.major.to_string().len();
                }
                if i.minor.to_string().len() > self.size_minor {
                    self.size_minor = i.minor.to_string().len();
                }
                if i.time_str.len() > self.size_time_str {
                    self.size_time_str = i.time_str.len();
                }
                if i.name.len() > self.size_name {
                    self.size_name = i.name.len();
                }
        }
    }
}

pub fn my_print(mut res: Vec<Long_Listing>) -> Result<String, String> {
    res.sort_by(|a, b| {
        a.name.trim_start_matches('.').to_ascii_lowercase()
            .cmp(&b.name.trim_start_matches('.').to_ascii_lowercase())
    });
   
   let mut result_size = SizeData::new();

   result_size.full_sizedata(res.clone());

    let mut result: Vec<String> = Vec::new();
    for (v,i) in &mut res.iter().enumerate() {
        let mut the_data: String =  format!(
                "{perms:<size1$} {nlink:>size2$} {user:<size3$} {group:<size4$} \
                {major:<size6$} {minor:<size7$} {fsize:>size5$} {time:<size8$} ", 
                perms = i.tperms,  size1 = result_size.size_perms,
                nlink = i.nlink,  size2 = result_size.size_nlink,
                user  = i.user,  size3 = result_size.size_user,
                group = i.group,  size4 = result_size.size_group,
                major = if i.just_size{"".to_string()}else { i.major.to_string()} ,
                size6 = if i.just_size{0}else {result_size.size_major},
                minor = if i.just_size{"".to_string()}else { i.minor.to_string()} , 
                size7 = if i.just_size{0}else {result_size.size_minor},
                fsize = i.size,  size5 = result_size.size_size,
                time  = i.time_str,  size8 = result_size.size_time_str,
        );

        if i.ttype == "there_t" {
            let name  = format!(
                "{name:<size9$}",
                name = i.name.green().bold() , size9 = result_size.size_name,
            );
           the_data.push_str(&name);

        } else if  i.ttype == "folder" || i.ttype == "folder/" {
            let mut name  = format!(
                "{name:<size9$}",
                name = i.name.blue().bold() , size9 = result_size.size_name,
            );

            if i.ttype == "folder/" {
                name.push('/');
            }
           the_data.push_str(&name);

        } else if i.ttype == "symlink" {
            let name  = format!(
                "{name:<size9$}",
                name = i.name.truecolor(30, 133, 174).bold() , size9 = result_size.size_name,
            );

            the_data.push_str(&name);
            the_data.push_str(&i.link.yellow().bold());
        } else if i.ttype == "char_device" || i.ttype == "block_device" || i.ttype ==  "fifo" {
             let name  = format!(
                "{name:<size9$}",
                name = i.name.yellow().bold() , size9 = result_size.size_name,
            );
           the_data.push_str(&name);
        } else if i.ttype == "socket"  {

            let new_name = format!("{name:<size9$}", name = i.name.purple().bold() , size9 = result_size.size_name,);
            the_data.push_str(&new_name);
            the_data.push_str(&i.link.yellow().bold());

        } else if i.ttype == "regular_file" || i.ttype == "regular_file*"{
            let mut name  = format!(
                "{name:<size9$}",
                name = i.name , size9 = result_size.size_name,
            );

            if i.ttype == "regular_file*" {
                name.push('*');
            }
           the_data.push_str(&name);
        }
        
        result.push(the_data);
        if v != res.len() -1 {
            result.push("\n".to_string());
        }


    }

    Ok(result.join(""))
}
