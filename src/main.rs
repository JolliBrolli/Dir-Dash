use std::collections::HashMap;
use std::fs::{File, create_dir_all};
use std::io::stdin;

mod build_cache;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    create_dir_all("/home/joel/.cache/Dir-Dash/")?;
    let cache_path = "/home/joel/.cache/Dir-Dash/index.bin";
    let mut file_index: HashMap<String, Vec<String>> = Default::default();
    if std::path::Path::new(cache_path).exists() {
        println!("Thawing index from binary cache...");
        let file = File::open(cache_path)?;
        let mut reader = std::io::BufReader::new(file);
        let start = std::time::Instant::now();
        file_index = bincode::deserialize_from(&mut reader)?;
        println!("Thaw took: {:?}", start.elapsed());
    } else {
        println!("No cache found... Scanning System... May take a few seconds.");
        let start = std::time::Instant::now();
        build_cache::run_full_scan(&mut file_index)?;
        build_cache::save_index_to_disk(&file_index)?;
        println!("Scan and save took: {:?}", start.elapsed());
    }
    loop {
        println!("\nPlease input what file you'd like to open: \n(type q or quit to exit)");
        let mut input = String::new();
        stdin()
            .read_line(&mut input)
            .expect("cant read what is typed");
        let input = input.trim();
        match input {
            "q" | "quit" => {
                println!("Exiting Application...");
                break;
            }
            "" => println!("Please input something!"),
            _ => {
                let search_start = std::time::Instant::now(); // Start BEFORE the get()
                let search_result = file_index.get(input); // Do the work
                let duration = search_start.elapsed(); // Stop IMMEDIATELY after
                match search_result {
                    Some(paths) => {
                        println!("Search took: {:?}", duration);
                        for (i, path) in paths.iter().enumerate() {
                            println!("{}: {}", i + 1, path);
                        }
                        println!("Type the number to open, or Enter to cancel:");

                        // ... read another line of input ...
                    }

                    None => println!("not a file"),
                }
            }
        }
    }
    Ok(())
}
