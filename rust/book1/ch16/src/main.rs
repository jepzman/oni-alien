//! The till command: Book 1, Chapter 16.
use std::fs::File;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use b1_ch16::{barcode_is_valid, load_prices, pesos, ring};
use clap::{Parser, Subcommand};

// ANCHOR: cli
/// The workshop till on the command line.
#[derive(Parser)]
#[command(name = "till", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check a barcode's check digit
    Check {
        /// The 13 digits under the stripes
        barcode: u64,
    },
    /// Ring up a sale against a price list
    Ring {
        /// The price list: a CSV file with barcode,name,price_centavos
        #[arg(long)]
        prices: PathBuf,
        /// Print the receipt as JSON instead of text
        #[arg(long)]
        json: bool,
        /// What was scanned: BARCODE or BARCODE:QUANTITY
        #[arg(required = true)]
        scans: Vec<String>,
    },
}
// ANCHOR_END: cli

// ANCHOR: main
fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("till: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<ExitCode> {
    match cli.command {
        Command::Check { barcode } => {
            let ok = barcode_is_valid(barcode);
            println!(
                "{barcode}: {}",
                if ok { "valid" } else { "check digit is wrong" }
            );
            Ok(if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            })
        }
        Command::Ring {
            prices,
            json,
            scans,
        } => {
            let file =
                File::open(&prices).with_context(|| format!("cannot open {}", prices.display()))?;
            let receipt = ring(&load_prices(file)?, &scans)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&receipt)?);
            } else {
                for line in &receipt.lines {
                    println!(
                        "{:>2} x {:<20} {:>8}",
                        line.quantity,
                        line.name,
                        pesos(line.amount_centavos)
                    );
                }
                println!("{:<25} {:>8}", "TOTAL", pesos(receipt.total_centavos));
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}
// ANCHOR_END: main
