// SPDX-License-Identifier: MPL-2.0

mod aggregate;
mod api;
mod cache;

use std::cmp::Reverse;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use comfy_table::{Cell, Table, presets::UTF8_FULL};
use reqwest::Client;

use aggregate::{AggregateResult, MemberLookup, aggregate};
use api::{fetch_all_members, fetch_divisions};

#[derive(Parser)]
#[command(
    name = "oireachtas-votes",
    about = "Aggregate Dáil and Seanad votes by party affiliation"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show party vote breakdown across one or more divisions
    Tally {
        /// Filter to this chamber: dail or seanad
        #[arg(long, default_value = "dail")]
        chamber: String,

        /// Start date, inclusive (YYYY-MM-DD)
        #[arg(long)]
        from: Option<String>,

        /// End date, inclusive (YYYY-MM-DD)
        #[arg(long)]
        to: Option<String>,

        /// Refresh the cached member list even if one exists
        #[arg(long)]
        refresh_cache: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Tally {
            chamber,
            from,
            to,
            refresh_cache,
        } => {
            if chamber != "dail" && chamber != "seanad" {
                bail!("--chamber must be 'dail' or 'seanad'");
            }

            let client = Client::builder()
                .user_agent("oireachtas-votes/0.1 (github.com/michel-slm/oireachtas-votes)")
                .build()?;

            // Load members from cache or API
            eprintln!("Loading members…");
            let members = if refresh_cache || !cache::exists()? {
                let m = fetch_all_members(&client).await?;
                cache::save(&m)?;
                m
            } else {
                cache::load()?
            };
            eprintln!("  {} member records loaded", members.len());

            let lookup = MemberLookup::build(&members);

            // Fetch divisions
            eprintln!("Fetching divisions…");
            let divisions =
                fetch_divisions(&client, Some(&chamber), from.as_deref(), to.as_deref()).await?;
            eprintln!("  {} divisions fetched", divisions.len());

            if divisions.is_empty() {
                eprintln!("No divisions found for the given criteria.");
                return Ok(());
            }

            let result = aggregate(&divisions, &lookup);
            print_summary(&chamber, from.as_deref(), to.as_deref(), &result);
        }
    }

    Ok(())
}

fn print_summary(chamber: &str, from: Option<&str>, to: Option<&str>, result: &AggregateResult) {
    let chamber_label = if chamber == "dail" { "Dáil" } else { "Seanad" };
    let date_range = match (from, to) {
        (Some(f), Some(t)) => format!("{f} – {t}"),
        (Some(f), None) => format!("from {f}"),
        (None, Some(t)) => format!("up to {t}"),
        (None, None) => "all dates".to_string(),
    };
    println!("\n{chamber_label} votes by party — {date_range}");
    println!("Divisions counted: {}\n", result.division_count);

    let mut rows: Vec<(&String, &aggregate::PartyVotes)> = result.counts.iter().collect();
    rows.sort_by_key(|r| Reverse(r.1.total()));

    let mut table = Table::new();
    table.load_preset(UTF8_FULL);
    table.set_header(vec![
        Cell::new("Party"),
        Cell::new("Tá"),
        Cell::new("Níl"),
        Cell::new("Staon"),
        Cell::new("Total"),
    ]);

    for (code, votes) in &rows {
        let name = result
            .party_names
            .get(*code)
            .map(|s| s.as_str())
            .unwrap_or(code);
        table.add_row(vec![
            Cell::new(name),
            Cell::new(votes.ta),
            Cell::new(votes.nil),
            Cell::new(votes.staon),
            Cell::new(votes.total()),
        ]);
    }

    println!("{table}");

    if !result.unresolved.is_empty() {
        eprintln!(
            "\nWarning: {} member code(s) could not be resolved to a party.",
            result.unresolved.len()
        );
    }
}
