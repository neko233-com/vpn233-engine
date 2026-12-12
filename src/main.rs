use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use clash_lib::{
    start_scaffold_with_overrides, Config, Options, StartupOverrides, TokioRuntime,
};

#[derive(Parser, Debug)]
#[command(name = "vpn233-engine", disable_help_subcommand = true)]
struct Cli {
    /// Data directory (profiles, cache, logs).
    #[arg(short = 'd', long = "directory")]
    directory: Option<String>,

    /// Configuration file, mihomo/clash YAML.
    #[arg(short = 'c', short_alias = 'f', long = "config", default_value = "config.yaml")]
    config: String,

    /// Also write logs to this file.
    #[arg(short = 'l', long = "log-file")]
    log_file: Option<String>,

    /// Mihomo-compatible behavior, including the controller API.
    #[arg(long)]
    compatibility: bool,

    /// Print the engine version and exit.
    #[arg(short = 'v', short_alias = 'V', long = "version")]
    version: bool,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.version {
        println!("vpn233-engine {} (clash-lib)", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let config = PathBuf::from(&cli.config)
        .canonicalize()
        .with_context(|| format!("resolve config {}", cli.config))?;
    let cwd = match cli.directory {
        Some(dir) => PathBuf::from(dir),
        None => std::env::current_dir()?,
    };
    let cwd_string = cwd.to_string_lossy().to_string();
    let config_path = config.to_string_lossy().to_string();

    let opts = Options {
        config: Config::File(config_path.clone()),
        cwd: Some(cwd_string),
        rt: Some(TokioRuntime::MultiThread),
        log_file: cli.log_file,
        config_path: Some(config_path),
    };
    let overrides = StartupOverrides {
        compatibility: cli.compatibility,
        standalone: true,
        launch_dir: Some(cwd),
        ..StartupOverrides::default()
    };

    start_scaffold_with_overrides(opts, overrides).map_err(|e| anyhow::anyhow!("{e}"))
}
