use std::env;
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    // 1. Basic Argument Validation
    if args.len() < 2 || args.len() > 3 {
        let program_name = args.first().map(|s| s.as_str()).unwrap_or("basename");
        eprintln!("Usage: {} NAME [SUFFIX]", program_name);
        process::exit(1);
    }

    let path_str = &args[1];
    let suffix = args.get(2).map(|s| s.as_str());

    // 2. Handle the empty string edge case
    if path_str.is_empty() {
        println!();
        return;
    }

    // 3. Extract the base name
    let path = Path::new(path_str);
    let mut base_name = match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => {
            // If Path::file_name() returns None, it is likely the root directory "/"
            // GNU basename behavior: `basename /` or `basename //` outputs `/`
            if path_str.chars().all(|c| c == '/') {
                "/".to_string()
            } else {
                "".to_string()
            }
        }
    };

    // 4. Strip the suffix if provided
    if let Some(suf) = suffix {
        // GNU basename does not strip the suffix if it constitutes the entire base name.
        // For example, `basename .txt .txt` should return `.txt`, not an empty string.
        if base_name.ends_with(suf) && base_name.len() > suf.len() {
            let new_len = base_name.len() - suf.len();
            base_name.truncate(new_len);
        }
    }

    // 5. Print the final result
    println!("{}", base_name);
}