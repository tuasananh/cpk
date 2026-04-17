mod cli;
mod config;
mod parser;
mod tester;
mod types;

use clap::Parser;
use cli::{Cli, Commands};
use config::{RED, RESET};

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Parse => parser::run_parser(),
        Commands::Test { file, test_number } => {
            if let Err(err) = tester::run_tests(&file, test_number) {
                eprintln!("{}Error: {}{}", RED, err, RESET);
                std::process::exit(1);
            }
        }
    }
}
