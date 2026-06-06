use clap::Parser;
use std::path::PathBuf;

mod config;
mod payout;
use config::BitcoinConfig;
use payout::{send_payout, PayoutConfig};

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Rust payout config loader, validator, and payout helper"
)]
struct Args {
    /// Path to the Bitcoin payout configuration file
    #[arg(short, long, default_value = "bitcoin-config.toml")]
    config: PathBuf,

    /// Amount of BTC to payout
    #[arg(short, long)]
    amount: Option<f64>,

    /// Run payout in dry-run mode (no RPC transaction is sent)
    #[arg(long, default_value_t = false)]
    dry_run: bool,
}

fn main() {
    let args = Args::parse();

    println!("Rust payout helper starting...");
    println!("Loading config from: {}", args.config.display());
    println!("Project layout: src/, bitcoin-config.toml, .vscode/, README.md");

    let config = match BitcoinConfig::load(&args.config) {
        Ok(config) => config,
        Err(err) => {
            eprintln!("Error: {}", err);
            std::process::exit(1);
        }
    };

    if let Err(err) = config.validate() {
        eprintln!("Config validation failed: {}", err);
        std::process::exit(1);
    }

    println!("Bitcoin payout address loaded: {}", config.payout_address);
    println!("Address validation: OK");

    if let Some(amount) = args.amount {
        println!("Payout amount requested: {} BTC", amount);
        let payout_cfg =
            match PayoutConfig::from_env(amount, config.payout_address.clone(), args.dry_run) {
                Ok(cfg) => cfg,
                Err(err) => {
                    eprintln!("Payout configuration failed: {}", err);
                    std::process::exit(1);
                }
            };

        match send_payout(payout_cfg) {
            Ok(txid) => {
                println!("Payout successful: {}", txid);
            }
            Err(err) => {
                eprintln!("Payout failed: {}", err);
                std::process::exit(1);
            }
        }
    } else {
        println!("No payout amount specified; validation only.");
    }

    println!("Rust application runtime status: OK");
}
