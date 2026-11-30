use clap::Parser;
use dedup::build_report;
use dedup::decode_lines;
use dedup::hash_reader;
use dedup::ReportOptions;
use std::fs::File;
use std::io;
use std::path::Path;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(about = "Find duplicate files by hashing a directory or filtering a digest report.")]
struct Options {
    /// Recursively hash files under this directory instead of reading a report file
    #[arg(short, long, value_name = "DIRECTORY")]
    sha_path: Option<PathBuf>,
    /// Read digest-and-path entries from this report file
    #[arg(value_name = "FILE")]
    file_path: Option<PathBuf>,
    /// Print matching digest-and-path entries without their occurrence counts
    #[arg(short, long, value_name = "FILTER")]
    filter: bool,
    /// Include digests found at least this many times
    #[arg(short, long, value_name = "COUNT_MIN", default_value = "2")]
    count_min: u64,
    /// Include digests found no more than this many times
    #[arg(long, value_name = "COUNT_MAX", default_value = "18446744073709551615")]
    count_max: u64,
    /// Include only digests found exactly this many times; takes precedence over other count and digest filters
    #[arg(long, value_name = "COUNT_EQUAL")]
    count_equal: Option<u64>,
    /// Include only entries with this digest (unless --count-equal is set)
    #[arg(long, value_name = "DIGEST_EQUAL")]
    digest_equal: Option<String>,
    /// Sort entries by descending occurrence count, then by digest and path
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
    let bytes = std::fs::read(filename)?;
    decode_lines(&bytes)
}