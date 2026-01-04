use std::fs; // Module for file system manipulation operations
use std::io; // Input/Output module to perform read/write operations

fn main() {
    // In Rust we usually write other function for buisness logic and main function is used to exit from the process.
    // This structure is a best practice for managing error propagation and improving code structure.
    std::process::exit(decompress());
}

fn decompress() -> i32 {
    // Collect command-line arguments
    let args: Vec<_> = std::env::args().collect();

    if args.len() < 2 {
        println!("Usage: cargo run <filename>");
        return 1;
    }

    // Path of the zip file to be decompressed
    let filename = std::path::Path::new(&args[1]);

    // Open the zip file
    let file = fs::File::open(&filename).expect("Failed to open the zip file");

    // Create a ZipArchive from the opened file
    let mut archive = zip::ZipArchive::new(file).expect("Failed to read zip archive");

    // Iterate over all files inside the zip archive
    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .expect("Failed to access file inside zip archive");

        let outpath = match file.enclosed_name() {
            // To validate the outpath is safe to avoid attacker to craft a ZIP archive that will overwrite critical files
            Some(path) => path.to_owned(), // to_owned() converts it into an owned PathBuf(necessary to store/use the path independently)
            None => continue, // If the ZIP entry’s path is unsafe, enclosed_name() returns None

            /*
                What this does in English:
                Try to get a safe file path from the ZIP entry.
                If it’s safe, make an owned copy and store it in outpath.
                If it’s unsafe, skip this file. 
            */
        };

        {
            // Print file comment if present
            let comment = file.comment();
            if !comment.is_empty() {
                println!("File {} comment: {}", i, comment);
            }
        }

        if file.name().ends_with('/') {
            // Handle directory entries
            println!("File {} extracted to \"{}\"", i, outpath.display());

            // Recursively create directory and parent directories if missing
            fs::create_dir_all(&outpath).expect("Failed to create output directory");
        } else {
            // Handle regular file entries
            println!(
                "File {} extracted to \"{}\" ({} bytes)",
                i,
                outpath.display(),
                file.size()
            );

            // Ensure parent directory exists before writing file
            if let Some(parent) = outpath.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent).expect("Failed to create parent directory");
                }
            }

            // Create output file
            let mut outfile = fs::File::create(&outpath).expect("Failed to create output file");

            // Copy file contents from zip archive to output file
            io::copy(&mut file, &mut outfile).expect("Failed to write extracted file");
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            // Restore original Unix file permissions if available
            if let Some(mode) = file.unix_mode() {
                fs::set_permissions(&outpath, fs::Permissions::from_mode(mode))
                    .expect("Failed to set file permissions");
            }
        }
    }

    // Return success exit code
    0
}
