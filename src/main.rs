// SPDX-License-Identifier: MPL-2.0

mod aggregate;
mod api;
mod cache;

use std::cmp::Reverse;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};
use comfy_table::{Cell, Table, presets::UTF8_FULL};
use reqwest::Client;

use aggregate::{AggregateResult, DebateKey, MemberLookup, aggregate, aggregate_by_debate};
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

        /// Group results by debate section instead of one combined table
        #[arg(long)]
        by_debate: bool,

        /// Filter to a specific debate via its oireachtas.ie URL,
        /// e.g. https://www.oireachtas.ie/en/debates/debate/dail/2026-06-17/67/
        /// (sets --chamber and --from/--to automatically)
        #[arg(long, conflicts_with_all = ["from", "to"])]
        debate_url: Option<String>,

        /// Refresh the cached member list even if one exists
        #[arg(long)]
        refresh_cache: bool,
    },
}

/// Parsed components of an oireachtas.ie debate URL.
struct DebateUrlParts {
    chamber: String,
    date: String,
    /// Section number as it appears in the URL (e.g. "67")
    section_num: String,
}

fn parse_debate_url(url: &str) -> Result<DebateUrlParts> {
    // Strip scheme+host if present, then strip query string.
    // Expected path: /en/debates/debate/{chamber}/{date}/{section}/
    let path = if let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    {
        rest.splitn(2, '/').nth(1).unwrap_or("")
    } else {
        url
    };
    let path = path.split('?').next().unwrap_or(path).trim_matches('/');

    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    // ["en", "debates", "debate", chamber, date, section]
    if segments.len() < 6 || segments[0] != "en" || segments[2] != "debate" {
        bail!(
            "URL does not look like an Oireachtas debate URL \
             (expected /en/debates/debate/{{chamber}}/{{date}}/{{section}}/)"
        );
    }
    Ok(DebateUrlParts {
        chamber: segments[3].to_string(),
        date: segments[4].to_string(),
        section_num: segments[5].to_string(),
    })
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Tally {
            mut chamber,
            mut from,
            mut to,
            by_debate,
            debate_url,
            refresh_cache,
        } => {
            // Parse debate URL if provided, overriding chamber/date.
            let debate_section_filter: Option<String>;
            if let Some(ref url) = debate_url {
                let parts = parse_debate_url(url).context("parsing --debate-url")?;
                chamber = parts.chamber;
                from = Some(parts.date.clone());
                to = Some(parts.date.clone());
                debate_section_filter = Some(format!("dbsect_{}", parts.section_num));
            } else {
                debate_section_filter = None;
            }

            if chamber != "dail" && chamber != "seanad" {
                bail!("--chamber must be 'dail' or 'seanad'");
            }

            let client = Client::builder()
                .user_agent("oireachtas-votes/0.1 (github.com/michel-slm/oireachtas-votes)")
                .build()?;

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

            eprintln!("Fetching divisions…");
            let divisions = fetch_divisions(
                &client,
                Some(&chamber),
                from.as_deref(),
                to.as_deref(),
                debate_section_filter.as_deref(),
            )
            .await?;
            eprintln!("  {} divisions fetched", divisions.len());

            if divisions.is_empty() {
                if debate_url.is_some() {
                    eprintln!(
                        "No divisions found for that debate section. \
                         The section number in the URL may use a different \
                         scheme from the API's dbsect_N IDs. \
                         Try omitting --debate-url and using --from/--to with --by-debate."
                    );
                } else {
                    eprintln!("No divisions found for the given criteria.");
                }
                return Ok(());
            }

            let chamber_label = if chamber == "dail" { "Dáil" } else { "Seanad" };
            let date_range = match (from.as_deref(), to.as_deref()) {
                (Some(f), Some(t)) if f == t => f.to_string(),
                (Some(f), Some(t)) => format!("{f} – {t}"),
                (Some(f), None) => format!("from {f}"),
                (None, Some(t)) => format!("up to {t}"),
                (None, None) => "all dates".to_string(),
            };

            if by_debate || debate_url.is_some() {
                let groups = aggregate_by_debate(&divisions, &lookup);
                for (key, result) in &groups {
                    print_debate_section(chamber_label, &date_range, key, result);
                }
                let total_unresolved: usize = groups.iter().map(|(_, r)| r.unresolved.len()).sum();
                if total_unresolved > 0 {
                    eprintln!(
                        "\nWarning: {total_unresolved} member code(s) could not be \
                         resolved to a party across all sections."
                    );
                }
            } else {
                let result = aggregate(&divisions, &lookup);
                print_summary(chamber_label, &date_range, &result);
            }
        }
    }

    Ok(())
}

fn party_table(result: &AggregateResult, show_totals: bool) -> Table {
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
    if show_totals {
        let ta: u32 = rows.iter().map(|(_, v)| v.ta).sum();
        let nil: u32 = rows.iter().map(|(_, v)| v.nil).sum();
        let staon: u32 = rows.iter().map(|(_, v)| v.staon).sum();
        table.add_row(vec![
            Cell::new("TOTAL"),
            Cell::new(ta),
            Cell::new(nil),
            Cell::new(staon),
            Cell::new(ta + nil + staon),
        ]);
    }
    table
}

fn print_summary(chamber_label: &str, date_range: &str, result: &AggregateResult) {
    println!("\n{chamber_label} votes by party — {date_range}");
    println!("Divisions counted: {}\n", result.division_count);
    println!("{}", party_table(result, false));
    if !result.unresolved.is_empty() {
        eprintln!(
            "\nWarning: {} member code(s) could not be resolved to a party.",
            result.unresolved.len()
        );
    }
}

fn print_debate_section(
    chamber_label: &str,
    date_range: &str,
    key: &DebateKey,
    result: &AggregateResult,
) {
    println!(
        "\n━━━ {chamber_label} · {date_range} · {} ({}) ━━━",
        key.title, key.section_id
    );
    println!("Divisions: {}\n", result.division_count);
    println!("{}", party_table(result, true));
}
