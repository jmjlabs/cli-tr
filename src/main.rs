use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use clap::Parser;
use cli_tr::{build_mode, tr_stream};

#[derive(Parser, Debug)]
#[command(
    name = "cli-tr",
    version,
    about = "Translate, squeeze, or delete characters from stdin"
)]
struct Cli {
    /// Delete characters in SET1, do not translate
    #[arg(short = 'd', long = "delete")]
    delete: bool,

    /// Replace each sequence of a repeated character with a single occurrence
    #[arg(short = 's', long = "squeeze-repeats")]
    squeeze: bool,

    /// First character set
    set1: String,

    /// Second character set (optional for -d or -s)
    set2: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mode = match build_mode(cli.delete, cli.squeeze, &cli.set1, cli.set2.as_deref()) {
        Ok(m) => m,
        Err(msg) => {
            eprintln!("cli-tr: {msg}");
            return ExitCode::FAILURE;
        }
    };

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout.lock());

    if let Err(err) = tr_stream(stdin.lock(), &mut writer, &mode) {
        if err.kind() != io::ErrorKind::BrokenPipe {
            eprintln!("cli-tr: {err}");
            return ExitCode::FAILURE;
        }
    }
    let _ = writer.flush();
    ExitCode::SUCCESS
}
