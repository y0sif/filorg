use std::fs::read_dir;
use std::io::stdin;
use std::path::PathBuf;
use std::collections::HashMap;
use clap::Parser;

#[derive(Debug)]
struct OrganizationSummary {
    total_files: u32,
    directories: HashMap<String, u32>,
}

impl OrganizationSummary {
    fn new() -> Self {
        Self {
            total_files: 0,
            directories: HashMap::new(),
        }
    }
    
    fn add_file(&mut self, directory: &str) {
        self.total_files += 1;
        *self.directories.entry(directory.to_string()).or_insert(0) += 1;
    }
    
    fn print_summary(&self, simulate: bool) {
        if self.total_files == 0 {
            println!("📭 No files found to organize");
            return;
        }
        
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        if simulate {
            println!("📊 SIMULATION SUMMARY");
        } else {
            println!("📊 ORGANIZATION SUMMARY");
        }
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        
        let action = if simulate { "would be moved" } else { "moved" };
        println!("🗂️  Total files {}: {}", action, self.total_files);
        println!();
        
        // Sort directories by count (descending) for better readability
        let mut sorted_dirs: Vec<(&String, &u32)> = self.directories.iter().collect();
        sorted_dirs.sort_by(|a, b| b.1.cmp(a.1));
        
        for (directory, count) in sorted_dirs {
            println!("   📁 {}: {} files", directory, count);
        }
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    }
}

#[derive(Parser)]
#[command(name = "filorg")]
#[command(about = "A file organization tool that sorts files into directories based on their extensions")]
#[command(version)]
struct Args {
    /// The directory to organize
    path: Option<String>,
    
    /// Simulate the organization without actually moving files
    #[arg(long, short)]
    simulate: bool,
    
    /// Create test files for demonstration
    #[arg(long)]
    create_test: bool,
}

fn main() {
    let args = Args::parse();
    
    let path = match args.path {
        Some(p) => p,
        None => get_user_input(),
    };
    
    if args.create_test {
        create_test_files(&path);
        println!("✅ Test files created in: {}", path);
        println!("💡 Now run 'filorg {} --simulate' to see what would be organized", path);
        println!("💡 Or run 'filorg {}' to actually organize the files", path);
        return;
    }
    
    let file_types = create_file_types();
    
    if let Err(e) = organize_directory(&path, &file_types, args.simulate) {
        eprintln!("Error organizing directory: {}", e);
    }
}

fn get_user_input() -> String {
    let mut path = String::new();
    println!("Enter the path to the directory:");
    stdin().read_line(&mut path).expect("Failed to read line");
    path.trim().to_string()
}

fn organize_directory(path: &str, file_types: &std::collections::HashMap<&str, &str>, simulate: bool) -> Result<(), Box<dyn std::error::Error>> {
    let entries = read_dir(path)?;
    let mut summary = OrganizationSummary::new();
    
    if simulate {
        println!("🔍 SIMULATION MODE - No files will be moved");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    }
    
    for entry in entries {
        let entry = entry?;
        if is_file(&entry) {
            let target_dir = process_file(&entry, file_types, path, simulate)?;
            summary.add_file(&target_dir);
        }
    }
    
    if simulate {
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("💡 Run without --simulate to actually move the files");
        println!();
    }
    
    summary.print_summary(simulate);
    
    Ok(())
}

fn is_file(entry: &std::fs::DirEntry) -> bool {
    entry.file_type().map_or(false, |ft| !ft.is_dir())
}

fn process_file(
    entry: &std::fs::DirEntry, 
    file_types: &std::collections::HashMap<&str, &str>, 
    base_path: &str,
    simulate: bool
) -> Result<String, Box<dyn std::error::Error>> {
    let file_name = entry.file_name();
    let file_path = entry.path();
    
    // Print file information
    if let Some(ext) = file_path.extension() {
        println!("📁 File: {} (Extension: {})", 
                file_name.to_string_lossy(), 
                ext.to_string_lossy());
    } else {
        println!("📁 File: {} (No extension)", 
                file_name.to_string_lossy());
    }
    
    // Determine target directory
    let target_dir = determine_target_directory(&file_path, file_types);
    
    if simulate {
        println!("   ➜ Would move to: {}", target_dir);
    } else {
        println!("   ➜ Moving to: {}", target_dir);
        // Create directory and move file
        let full_dir = create_dir(&target_dir, base_path);
        move_file(file_name.to_str().unwrap(), file_path, full_dir);
    }
    
    Ok(target_dir)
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
    println!("🔧 Creating test files in: {}", path);
    
    // Create the directory if it doesn't exist
    if let Err(e) = std::fs::create_dir_all(path) {
        eprintln!("Failed to create directory {}: {}", path, e);
        return;
    }
    
    let file_types = vec!["txt", "jpg", "png", "mp4", "mp3", "pdf", "doc", "docx", "xlsx", "pptx", "ppt", "zip", "rar"];
    let mut created_count = 0;
    
    for ext in file_types {
        let file_name = format!("test.{}", ext);
        let file_path = std::path::Path::new(path).join(&file_name);
        
        match std::fs::write(&file_path, "test content") {
            Ok(_) => {
                println!("   ✓ Created: {}", file_name);
                created_count += 1;
            },
            Err(e) => {
                eprintln!("   ✗ Failed to create {}: {}", file_name, e);
            }
        }
    }
    
    println!("📊 Created {} test files", created_count);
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