use std::fs::read_dir;
use std::io::stdin;
use std::path::PathBuf;

fn main() {
    let path = get_user_input();
    let file_types = create_file_types();
    
    create_test_files(&path);
    
    if let Err(e) = organize_directory(&path, &file_types) {
        eprintln!("Error organizing directory: {}", e);
    }
}

fn get_user_input() -> String {
    let mut path = String::new();
    println!("Enter the path to the directory:");
    stdin().read_line(&mut path).expect("Failed to read line");
    path.trim().to_string()
}

fn organize_directory(path: &str, file_types: &std::collections::HashMap<&str, &str>) -> Result<(), Box<dyn std::error::Error>> {
    let entries = read_dir(path)?;
    
    for entry in entries {
        let entry = entry?;
        if is_file(&entry) {
            process_file(&entry, file_types, path)?;
        }
    }
    
    Ok(())
}

fn is_file(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().map_or(false, |ft| !ft.is_dir())
}

fn process_file(
    entry: &std::fs::DirEntry, 
    file_types: &std::collections::HashMap<&str, &str>, 
    base_path: &str
) -> Result<(), Box<dyn std::error::Error>> {
    let file_name = entry.file_name();
    let file_path = entry.path();
    
    // Print file information
    if let Some(ext) = file_path.extension() {
        println!("File: {} (Extension: {})", 
                file_name.to_string_lossy(), 
                ext.to_string_lossy());
    }
    
    // Determine target directory
    let target_dir = determine_target_directory(&file_path, file_types);
    println!("Move to: {}", target_dir);
    
    // Create directory and move file
    let full_dir = create_dir(&target_dir, base_path);
    move_file(file_name.to_str().unwrap(), file_path, full_dir);
    
    Ok(())
}

fn determine_target_directory(
    file_path: &std::path::Path, 
    file_types: &std::collections::HashMap<&str, &str>
) -> String {
    let extension = file_path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");
    
    file_types.get(extension)
        .map(|&dir| dir.to_string())
        .unwrap_or_else(|| "Miscellaneous".to_string())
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