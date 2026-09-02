use clap::Parser;
use dedup::build_report;
use dedup::hash_reader;
use dedup::ReportOptions;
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
    sorted: bool,
}

fn main() {
    let options = Options::parse();
    if let Err(err) = run(options) {
        eprintln!("{}", err);
    }
}

fn run(options: Options) -> io::Result<()> {
    if let Some(file_path) = options.file_path.clone() {
        run_report_mode(file_path, &options)
    } else {
        let root = options.sha_path.as_deref().unwrap_or(Path::new("."));
        run_hash_mode(root)
    }
}

fn run_hash_mode(root: &Path) -> io::Result<()> {
    for entry in WalkDir::new(root).into_iter() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                eprintln!("error {}", err);
                continue;
            }
        };

        if !entry.file_type().is_file() {
            continue;
        }

        let file_path = entry.path();
        match File::open(file_path) {
            Ok(mut file) => match hash_reader(&mut file) {
                Ok(digest) => println!("{} {}", digest, file_path.display()),
                Err(err) => println!("error {} {}", err, file_path.display()),
            },
            Err(err) => println!("error {} {}", err, file_path.display()),
        }
    }

    Ok(())
}

fn run_report_mode(file_path: PathBuf, options: &Options) -> io::Result<()> {
    let lines = read_lines(file_path)?;
    let report_options = ReportOptions {
        filter: options.filter,
        count_min: options.count_min,
        count_max: options.count_max,
        count_equal: options.count_equal,
        digest_equal: options.digest_equal.clone(),
        sorted: options.sorted,
    };

    for line in build_report(&lines, &report_options) {
        println!("{}", line);
    }

    Ok(())
}

fn read_lines<P>(filename: P) -> io::Result<Vec<String>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    io::BufReader::new(file).lines().collect()
}