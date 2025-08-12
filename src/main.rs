use std::fs::read_dir;
use std::path::PathBuf;
use std::collections::HashMap;
use clap::Parser;
use phf::phf_map;

static FILE_TYPES: phf::Map<&'static str, &'static str> = phf_map! {
    "txt" => "Text",
    "jpg" => "Image",
    "png" => "Image",
    "mp4" => "Video",
    "mkv" => "Video",
    "mp3" => "Audio",
    "wav" => "Audio",
    "pdf" => "Document",
    "doc" => "Document",
    "docx" => "Document",
    "xlsx" => "Document",
    "pptx" => "Presentation",
    "ppt" => "Presentation",
    "zip" => "Compressed Files",
    "rar" => "Compressed Files",
    "7z" => "Compressed Files",
    "tar" => "Compressed Files",
};

#[derive(Debug)]
struct Summary {
    total_files: u32,
    directories: HashMap<String, u32>,
}

impl Summary {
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
    path: String,
    
    /// Simulate the organization without actually moving files
    #[arg(long, short)]
    simulate: bool,
    
    /// Create test files for demonstration
    #[arg(long)]
    create_test: bool,
}

fn main() {
    let args = Args::parse();
    
    if args.create_test {
        create_test_files(&args.path);
        println!("✅ Test files created in: {}", args.path);
        println!("💡 Now run 'filorg {} --simulate' to see what would be organized", args.path);
        println!("💡 Or run 'filorg {}' to actually organize the files", args.path);
        return;
    }
    
    if let Err(e) = organize_directory(&args.path, args.simulate) {
        eprintln!("Error organizing directory: {}", e);
    }
}

fn organize_directory(path: &str, simulate: bool) -> Result<(), Box<dyn std::error::Error>> {
    let entries = read_dir(path)?;
    let mut summary = Summary::new();
    
    if simulate {
        println!("🔍 SIMULATION MODE - No files will be moved");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    }
    
    for entry in entries {
        let entry = entry?;
        if is_file(&entry) {
            let target_dir = process_file(&entry, path, simulate)?;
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
    let target_dir = determine_target_directory(&file_path);
    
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

fn determine_target_directory(file_path: &std::path::Path) -> String {
    let extension = file_path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("");
    
    FILE_TYPES.get(extension)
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
    
    let file_types = vec!["txt", "jpg", "png", "mp4", "mkv", "mp3", "wav", "pdf", "doc", "docx", "xlsx", "pptx", "ppt", "zip", "rar", "7z", "tar"];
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