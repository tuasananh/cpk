use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cpk")]
#[command(about = "Competitive programming helper", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Listen for Competitive Companion payloads
    Parse,
    /// Run tests for the specified C++ file
    Test {
        /// C++ file to compile and run
        file: String,
        /// Run a single test case by 1-based number
        #[arg(short = 't', long = "test", value_name = "NUM")]
        test_number: Option<usize>,
    },
}
