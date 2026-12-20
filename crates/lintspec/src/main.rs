use std::env;

use clap::{CommandFactory as _, Parser as _};
use clap_complete::{generate, generate_to};

use lintspec::cli::{Args, Commands, RunResult, read_config, run, write_default_config};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(any(feature = "slang", feature = "solar")))]
    compile_error!("no parser enabled, please enable feature `slang` or `solar`.");

    dotenvy::dotenv().ok(); // load .env file if present

    // parse config from CLI args, environment variables and the `.lintspec.toml` file.
    let args = Args::parse();
    match &args.command {
        Some(Commands::Init) => {
            let path = write_default_config()?;
            println!("Default config was written to {}", path.display());
            println!("Exiting");
            return Ok(());
        }
        Some(Commands::Completions { shell, out }) => {
            let mut cli = Args::command();
            if let Some(out) = out {
                generate_to(*shell, &mut cli, env!("CARGO_PKG_NAME"), out)?;
            } else {
                generate(
                    *shell,
                    &mut cli,
                    env!("CARGO_PKG_NAME"),
                    &mut std::io::stdout(),
                );
            }
            return Ok(());
        }
        None => {}
    }

    let sort_flag = args.sort.is_some();
    let config = read_config(args)?;
    if sort_flag && !config.output.json {
        eprintln!("warning: `--sort` is deprecated and does nothing, files are always sorted");
    }

    match (run(&config)?, config.output.exit_zero) {
        (RunResult::NoDiagnostics, _) | (RunResult::SomeDiagnostics, true) => Ok(()),
        (RunResult::SomeDiagnostics, false) => std::process::exit(1),
    }
}
