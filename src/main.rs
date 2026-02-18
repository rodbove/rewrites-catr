use std::fs;
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: catr <file>");
        process::exit(1);
    }

    let filename = &args[1];

    let contents = match fs::read_to_string(filename) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading '{}': {}", filename,e);
            process::exit(1);
        }
    };

    print!("{}", contents);
}
