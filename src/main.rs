use walkdir::WalkDir;
use clap::Parser;
use std::path::PathBuf;
use std::io;
use sha2::Digest;
use sha2::Sha256;

#[derive(Parser)]
struct Options {
    #[arg(short, long, value_name = "PATH")]
    path: Option<PathBuf>,
}

fn main() {
    let options = Options::parse();

    for entry in WalkDir::new(options.path.unwrap_or(".".into()))
        .into_iter()
        {
        let entry = entry.unwrap();
        if entry.file_type().is_file() {
            let path = entry.path();
            let mut file = std::fs::File::open(path).unwrap();
                let mut hasher = Sha256::new();
                let res = io::copy(&mut file, &mut hasher);
                match res {
                    Ok(_) => {
                        let x = hasher.finalize();
                        println!("{:x} {}", x, path.display())
                    }
                    Err(err) => {
                        println!("error {} {}", err, path.display())
                    }
                }
        }
    }
}