// * Desarrolla un programa que analice varios archivos simultáneamente.
use std::{error::Error, fs::File, path::Path, thread};

#[derive(Debug)]
struct InfoFile {
    name: String,
    path: String,
    size: u64,
}

const DIR: &str = "/Users/user/Downloads/test";

fn get_info_file(path_str: &str) -> Result<InfoFile, Box<dyn Error>> {
    let path = Path::new(path_str);
    let file = File::open(path)?;
    let size = file.metadata()?.len();
    let info_file = InfoFile {
        name: match path.file_stem() {
            Some(name_file) => name_file.to_string_lossy().to_string(),
            None => String::new(),
        },
        path: path.to_string_lossy().to_string(),
        size,
    };
    Ok(info_file)
}

fn main() {
    let mut handles = Vec::new();
    let files = vec![
        "test.txt",
        "test2.txt",
        "test3.txt",
        "test4.txt",
        "test5.txt",
    ];
    let mut info_files: Vec<Option<InfoFile>> = Vec::new();

    for file in files {
        let handle = thread::spawn(move || {
            let path_str = format!("{}/{}", DIR, file);
            match get_info_file(&path_str) {
                Ok(result) => Some(result),
                Err(err) => {
                    eprintln!("Error: {}", err);
                    return None;
                }
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        match handle.join() {
            Ok(result) => info_files.push(result),
            Err(err) => eprintln!("Un hilo ha fallado: {:?}", err),
        }
    }

    for file in info_files {
        println!("{:?}", file);
    }

    println!("todos los hilos terminaron");
}
