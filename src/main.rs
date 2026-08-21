use std::{fs::{self, OpenOptions}, io::{ErrorKind, Write}, process::exit};
use owo_colors::*;

#[derive(Debug)]
struct _CLI {
    contents: String,
    name_file: String
}

fn _help() {
    println!("{}","al --help to display all the commands\n\t-cf CREATE FILE\n\t-rd READ FILE\n\t-df DELETE FILE\n\t-cd CREATE DIRECTORY\n\t-dd DELETE DIRECTORY".green());
    exit(0);
}

fn main() {
    let list_option: [&str; 7] = ["-cf", "-rf", "-df", "-cd", "-dd", "--contents", "--help"];
    let args: Vec<String> = std::env::args().collect();
    for i in 0..args.len() {
        if args[i].contains(list_option[0]) {
            let create_file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(args[i+1].as_str());
            match create_file {
                Ok(_) => println!("Created File {} successfully", args[i+1]),
                Err(err) => match err.kind() {
                    ErrorKind::AlreadyExists => println!("File Already Exists"),
                    _ => println!("unexpected error {}", err)
                }
            }
        }
    }
}


fn _test_case(args: Vec<String>, list_option: [&str; 7]) {
    if args.len() <= 1 || args.contains(&list_option[6].to_string()) {
        _help();
    }
    let file_name;
    if args.contains(&list_option[0].to_string()) {
        file_name = &args[2];
        let create_file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(file_name);
        match create_file {
            Ok(mut files) => {
                println!("File created successfully !");
                if args.len() > 3 && args.contains(&list_option[5].to_string()) {
                    if let Err(e) = files.write_all(args[4].as_bytes()) {
                        eprintln!("Failed to write data : {}", e);
                    } 
                }
            },
            Err(error) => match error.kind() {
                ErrorKind::AlreadyExists => println!("Error : File already exists"),
                ErrorKind::PermissionDenied => println!("Error : Missing write permission"),
                ErrorKind::NotFound => println!("Error : The parent directory does not exists"),
                _ => println!("An unexpected error occurred : {:?}", error)
            }
        }
        // if args.len() > 3 && args[3].contains(list_option[5]) {
        //     println!("{}", args[3]);
        // }
    } else if args.contains(&list_option[1].to_string()) {

    } else if args.contains(&list_option[2].to_string()) {
        file_name = &args[2];
        let delete_file = fs::remove_file(file_name);
        match delete_file {
            Ok(_) => println!("File {} deleted successfully", file_name),
            Err(error) => match error.kind() {
                ErrorKind::NotFound => println!("File {} was already deleted or never existed", file_name),
                ErrorKind::PermissionDenied => eprintln!("Missing permission to delete this file"),
                _ => {
                    eprintln!("Failed to delete file : {:?}", error);
                }
            }
        }
    }
}

#[test]
fn test_file() {
    //let file = Path::new("index.html");
    // let display = file.display();
    // let paths = std::path::PathBuf::from("");
}