use std::collections::HashMap;
use walkdir::WalkDir;
use std::fs::File;

pub fn run_full_scan(
    file_index: &mut HashMap<String, Vec<String>>,
) -> Result<(), Box<dyn std::error::Error>> {
    for entry in WalkDir::new("/home/joel")
        .into_iter()
        // .filter_entry(|e| {
        //     let name = e.file_name().to_string_lossy();
        //     name != ".git" && 
        //     name != "target" && 
        //     name != "node_modules" && 
        //     name != ".cache" && 
        //     name != ".rustup" && 
        //     name != ".cargo" && 
        //     name != ".mozilla" && // Browser caches are massive
        //     name != ".local" // share/icons and trash are huge
        // })
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path().to_string_lossy().to_string();
            file_index.entry(name).or_default().push(path);
        }
    }
    Ok(())
}

pub fn save_index_to_disk(
    index: &HashMap<String, Vec<String>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create("/home/joel/.cache/Dir-Dash/index.bin")?;
    let mut writer = std::io::BufWriter::new(file);

    println!("Freezing index into binary bytes...");

    // Simple, direct, and fast.
    bincode::serialize_into(&mut writer, &index)?;

    Ok(())
}
