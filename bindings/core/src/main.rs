mod parsers;

use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// The path to the BlueBrick bindings project file
    project_path: PathBuf,
}

fn main() {
    let args = Args::parse();
    
    println!("{args:?}");
}
