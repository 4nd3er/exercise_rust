// * Desarrolla un programa que analice varios archivos simultáneamente.
use std::{error::Error, fs::File, path::Path, thread};

#[derive(Debug)]
struct InfoFile {
    name: String,
    dir: String,
    size: u64
}

const DIR: &str = "/Users/andero./Downloads/test";

fn get_info_file<'a>(path_str: &'a str) -> Result<InfoFile, Box<dyn Error>> {
    let path = Path::new(path_str);
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    let info_file = InfoFile {
        name: match path.file_stem() {
            Some(name_file) => name_file.to_string_lossy().to_string(),
            None => String::new()
        },
        dir: path.to_string_lossy().to_string(),
        size
    };
    Ok(info_file)
}

fn main() {
    let mut handles = Vec::new();
    let files = vec!["test.txt", "test2.txt", "test3.txt", "test4.txt", "test5.txt"];
    let mut info_files: Vec<InfoFile> = Vec::new();

    for file in files {
        let handle = thread::spawn(move || {
            let path_str = format!("{}/{}", DIR, file);
            match get_info_file(&path_str) {
                Ok(result) => result,
                Err(_) => InfoFile { name: String::new(), dir: String::new(), size: 0 }
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        let result = handle.join().unwrap();
        info_files.push(result);
    }

    for file in info_files {
        println!("{:?}", file);
    }

    println!("todos los hilos terminaron");
}