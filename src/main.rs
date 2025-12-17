use clap::Parser;
use sha2::Digest;
use sha2::Sha256;
use std::cmp::Ordering::Equal;
use std::cmp::Ordering::Greater;
use std::cmp::Ordering::Less;
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::BufRead;
use std::path::Path;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Parser)]
struct Options {
    /// Directory to walk and SHA digest
    #[arg(short, long, value_name = "DIRECTORY")]
    sha_path: Option<PathBuf>,
    /// Input file
    #[arg(value_name = "FILE")]
    file_path: Option<PathBuf>,
    /// filter, rather than report
    #[arg(short, long, value_name = "FILTER")]
    filter: bool,
    /// Count minimum
    #[arg(short, long, value_name = "COUNT_MIN", default_value = "2")]
    count_min: u64,
    /// Count maximum
    #[arg(long, value_name = "COUNT_MAX", default_value = "18446744073709551615")]
    count_max: u64,
    /// Match count
    #[arg(long, value_name = "COUNT_EQUAL")]
    count_equal: Option<u64>,
    /// Match digest
    #[arg(long, value_name = "DIGEST_EQUAL")]
    digest_equal: Option<String>,
    /// Sorted
    #[arg(long, value_name = "SORTED")]
    sorted: bool
}

fn main() {
    let options = Options::parse();
    if options.file_path.is_none() {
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
        if let Ok(lines) = read_lines(options.file_path.clone().unwrap()) {
            let mut map = HashMap::new();
            for line in lines.map_while(Result::ok) {
                 match line.split_once(' ') {
                     Some((digest, _file_path)) => {
                         let count = map.entry(digest.to_string()).or_insert(0);
                         *count += 1;
                     }
                     None => {}
                 }
            }
            if options.sorted {
                if let Ok(lines_again) = read_lines(options.file_path.unwrap()) {
                    let mut map_vec: Vec<_> = lines_again.map(|res|
                        match res.unwrap().split_once(' ') {
                            Some((digest, file_path)) => {
                                let count = map.get(digest).copied().unwrap_or(0);
                                let visible = match options.count_equal {
                                    Some(c) => count == c,
                                    None => match options.digest_equal {
                                        Some(ref d) => digest == d,
                                        None => (count >= options.count_min) && (count <= options.count_max)
                                    }
                                };
                                if visible {
                                    Some((count, digest.to_string(), file_path.to_string()))
                                } else {
                                    None
                                }
                            },
                            None => None
                        }).flatten().collect();
                     map_vec.sort_by(|x, y| {
                         match y.0.partial_cmp(&x.0).unwrap() {
                             Equal => x.partial_cmp(y).unwrap(),
                             Greater => Greater,
                             Less => Less
                             }
                         }
                     );
                     for x in map_vec {
                         println!("{} {} {}", x.0, x.1, x.2)
                     }
                } else {
                    println!("File not found second time for sort!")
                }
            } else {
                if let Ok(lines_again) = read_lines(options.file_path.unwrap()) {
                    for line in lines_again.map_while(Result::ok) {
                        match line.split_once(' ') {
                            Some((digest,
                                file_path)) => {
                                let count = map.get(digest).copied().unwrap_or(0);
                                let visible = match options.count_equal {
                                    Some(c) => count == c,
                                    None => match options.digest_equal {
                                        Some(ref d) => digest == d,
                                        None => (count >= options.count_min) && (count <= options.count_max)
                                    }
                                };
                                if visible {
                                    if options.filter {
                                        println!("{} {}", digest, file_path);
                                    } else {
                                        println!("{} {} {}", count, digest, file_path);
                                    }
                                }
                            }
                            None => {}
                        }
                    }
                } else {
                    println!("File not found second time!")
                }
            }
        } else {
            println!("File not found")
        }
    }
}

fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where P: AsRef<Path>, {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}