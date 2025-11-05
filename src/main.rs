use clap::Parser;
use sha2::Digest;
use sha2::Sha256;
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::path::Path;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Parser)]
struct Options {
    #[arg(short, long, value_name = "PATH")]
    sha_path: Option<PathBuf>,
    #[arg(short, long, value_name = "FILE")]
    dedup_path: Option<PathBuf>,
}

fn main() {
    let options = Options::parse();

    if options.dedup_path.is_none() {

        for entry in WalkDir::new(options.sha_path.unwrap_or(".".into()))
            .into_iter()
            {
            let entry = entry.unwrap();
            if entry.file_type().is_file() {
                let file_path = entry.path();
                let mut file = std::fs::File::open(file_path).unwrap();
                let mut hasher = Sha256::new();
                let res = io::copy(&mut file, &mut hasher);
                match res {
                    Ok(_) => {
                        let x = hasher.finalize();
                        println!("{:x} {}", x, file_path.display())
                    }
                    Err(err) => {
                        println!("error {} {}", err, file_path.display())
                    }
                }
            }
        }
    } else {

        if let Ok(lines) = read_lines(options.dedup_path.clone().unwrap()) {
            let mut map = HashMap::new();
             for line in lines.map_while(Result::ok) {
                 let (digest, _file_path) = line.split_once(' ').unwrap();
                 let digest_again = &*digest;
                 let count = map.entry(&digest_again).or_insert(0);
                 *count += 1;
            }

            if let Ok(lines_again) = read_lines(options.dedup_path.unwrap()) {
                for line in lines_again.map_while(Result::ok) {
                    let (digest, file_path) = line.split_once(' ').unwrap();
                    let digest_again = digest.clone();
                    let count = map.get(&digest).copied().unwrap_or(0);
                    println!("{} {} {}", count, digest_again, file_path);
                }
            } else {
                println!("Dedup file not found the second time")
            }
        } else {
            println!("Dedup file not found")
        }
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}