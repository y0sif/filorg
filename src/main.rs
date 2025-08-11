use std::fs::read_dir;
use std::io::stdin;
use std::path::PathBuf;
fn main() {
    //input user for path
    let mut path = String::new();
    println!("Enter the path to the directory:");
    stdin().read_line(&mut path).expect("Failed to read line");
    
    //trim the path to remove any trailing newline characters
    let path = path.trim();
    
    // hashmap to know what files should be moved to a directory depending on their extension
    // text files, images, documents, videos, misc, etc.
    // for simplicity, we will just use a hashmap with one entry
    let file_types = create_file_types();

    //read the directory
    match read_dir(path) {
        Ok(entries) => {
            for entry in entries {
                match entry {
                    Ok(e) => {
                        // print file name
                        if e.file_type().map_or(false, |ft| !ft.is_dir()) {
                            // print file extension
                            if let Some(ext) = e.path().extension() {
                                println!("File: {} (Extension: {})", e.file_name().to_string_lossy(), ext.to_string_lossy());
                            } 
                            // check if the file extension is in the hashmap
                            if let Some(dir) = file_types.get(&e.path().extension().and_then(|ext| ext.to_str()).unwrap_or("")) {
                                // print the directory to which the file should
                                // be moved
                                println!("Move to: {}", dir);
                                // move the file to the directory
                                let full_dir = create_dir(dir, path);
                                // use the path given by the user
                                // join the directory with the file name
                                move_file(e.file_name().to_str().unwrap(), e.path(), full_dir)
                            } else {
                                // if the file extension is not in the hashmap,
                                // print that it is a miscellaneous file
                                println!("Move to: Miscellaneous");

                                let full_dir = create_dir("Miscellaneous", path);

                                move_file(e.file_name().to_str().unwrap(), e.path(), full_dir)
                            }

                        }

                    },
                    Err(e) => eprintln!("Error reading entry: {}", e),
                }
            }
        },
        Err(e) => eprintln!("Error reading directory: {}", e),
    }
}

fn create_dir(dir_name: &str, path: &str) -> String {
    let full_dir = std::path::Path::new(path).join(dir_name);
    if !full_dir.exists() {
        std::fs::create_dir_all(full_dir.clone()).unwrap_or_else(|_| {
            eprintln!("Failed to create directory: {}", full_dir.display());
        });
    }
    
    return full_dir.to_string_lossy().to_string();
}

fn move_file(file_name: &str, old_path: PathBuf, new_path: String) {
    let new_path = std::path::Path::new(&new_path).join(file_name);
    if let Err(e) = std::fs::rename(old_path, new_path.clone()) {
        eprintln!("Failed to move file {} to {}: {}", file_name, new_path.display(), e);
    }
}

fn create_test_files(path: &str) {
    // This function is not used in the main function, but can be used to create test files
    // for testing purposes.
    let file_types = vec!["txt", "jpg", "png", "mp4", "mp3", "pdf", "doc", "docx", "xlsx", "pptx", "ppt", "zip", "rar"];
    for ext in file_types {
        let file_name = format!("test.{}", ext);
        let file_path = std::path::Path::new(path).join(&file_name);
        std::fs::write(file_path, "test").unwrap_or_else(|_| {
            eprintln!("Failed to create test file: {}", file_name);
        });
    }
}

fn create_file_types() -> std::collections::HashMap<&'static str, &'static str> {
    let mut file_types = std::collections::HashMap::new();
    file_types.insert("txt", "Text");
    file_types.insert("jpg", "Image");
    file_types.insert("png", "Image");
    file_types.insert("mp4", "Video");
    file_types.insert("mp3", "Audio");
    file_types.insert("pdf", "Document");
    file_types.insert("doc", "Document");
    file_types.insert("docx", "Document");
    file_types.insert("xlsx", "Document");
    file_types.insert("pptx", "Presentation");
    file_types.insert("ppt", "Presentation");
    file_types.insert("zip", "Compressed Files");
    file_types.insert("rar", "Compressed Files");
    file_types
}