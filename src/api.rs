// SPDX-License-Identifier: MPL-2.0
#![allow(dead_code)]

use anyhow::{Context, Result};
use chrono::NaiveDate;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const BASE_URL: &str = "https://api.oireachtas.ie/v1";
const PAGE_SIZE: u64 = 100;

// Generic paginated response wrapper

#[derive(Deserialize, Debug)]
pub struct ApiResponse<T> {
    pub head: Head,
    pub results: Vec<T>,
}

#[derive(Deserialize, Debug)]
pub struct Head {
    pub counts: Counts,
}

#[derive(Deserialize, Debug)]
pub struct Counts {
    #[serde(rename = "divisionCount")]
    pub division_count: Option<u64>,
    #[serde(rename = "memberCount")]
    pub member_count: Option<u64>,
    #[serde(rename = "resultCount")]
    pub result_count: u64,
}

// ── Division types ────────────────────────────────────────────────────────────

#[derive(Deserialize, Debug)]
pub struct DivisionResult {
    pub division: Division,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Division {
    pub date: NaiveDate,
    #[serde(rename = "voteId")]
    pub vote_id: String,
    pub outcome: String,
    pub subject: Subject,
    pub house: House,
    pub debate: Option<DebateRef>,
    pub tallies: Tallies,
}

#[derive(Deserialize, Debug, Clone)]
pub struct DebateRef {
    #[serde(rename = "showAs")]
    pub show_as: String,
    #[serde(rename = "debateSection")]
    pub debate_section: String,
    pub uri: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Subject {
    #[serde(rename = "showAs")]
    pub show_as: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct House {
    #[serde(rename = "houseCode")]
    pub house_code: String,
    #[serde(rename = "houseNo")]
    pub house_no: String,
    #[serde(rename = "showAs")]
    pub show_as: String,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Tallies {
    #[serde(rename = "taVotes")]
    pub ta_votes: Option<VoteTally>,
    #[serde(rename = "nilVotes")]
    pub nil_votes: Option<VoteTally>,
    #[serde(rename = "staonVotes")]
    pub staon_votes: Option<VoteTally>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VoteTally {
    pub tally: u32,
    pub members: Vec<MemberVote>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct MemberVote {
    pub member: VoteMember,
}

#[derive(Deserialize, Debug, Clone)]
pub struct VoteMember {
    #[serde(rename = "showAs")]
    pub show_as: String,
    #[serde(rename = "memberCode")]
    pub member_code: String,
}

// ── Member types ──────────────────────────────────────────────────────────────

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MemberResult {
    pub member: Member,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Member {
    #[serde(rename = "memberCode")]
    pub member_code: String,
    #[serde(rename = "fullName")]
    pub full_name: String,
    pub memberships: Vec<MembershipWrapper>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct MembershipWrapper {
    pub membership: Membership,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Membership {
    pub parties: Vec<PartyWrapper>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct PartyWrapper {
    pub party: ApiParty,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct ApiParty {
    #[serde(rename = "partyCode")]
    pub party_code: String,
    #[serde(rename = "showAs")]
    pub show_as: String,
    #[serde(rename = "dateRange")]
    pub date_range: DateRange,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct DateRange {
    pub start: Option<NaiveDate>,
    pub end: Option<NaiveDate>,
}

// ── HTTP fetching ─────────────────────────────────────────────────────────────

pub async fn fetch_all_members(client: &Client) -> Result<Vec<Member>> {
    let mut all_members = Vec::new();
    let mut skip = 0u64;

    loop {
        let url = format!("{BASE_URL}/members?limit={PAGE_SIZE}&skip={skip}");
        let resp: ApiResponse<MemberResult> = client
            .get(&url)
            .send()
            .await
            .context("fetching members")?
            .json()
            .await
            .context("parsing members response")?;

        let total = resp.head.counts.member_count.unwrap_or(u64::MAX);
        let count = resp.results.len() as u64;
        all_members.extend(resp.results.into_iter().map(|r| r.member));

        if count == 0 || all_members.len() as u64 >= total {
            break;
        }
        skip += count;
    }

    Ok(all_members)
}

pub async fn fetch_divisions(
    client: &Client,
    chamber: Option<&str>,
    date_start: Option<&str>,
    date_end: Option<&str>,
    debate_section: Option<&str>,
) -> Result<Vec<Division>> {
    let mut all_divisions = Vec::new();
    let mut skip = 0u64;

    loop {
        let mut url = format!("{BASE_URL}/divisions?limit={PAGE_SIZE}&skip={skip}");
        if let Some(ds) = date_start {
            url.push_str(&format!("&date_start={ds}"));
        }
        if let Some(de) = date_end {
            url.push_str(&format!("&date_end={de}"));
        }

        let resp: ApiResponse<DivisionResult> = client
            .get(&url)
            .send()
            .await
            .context("fetching divisions")?
            .json()
            .await
            .context("parsing divisions response")?;

        let total = resp.head.counts.division_count.unwrap_or(u64::MAX);
        let count = resp.results.len() as u64;

        let filtered = resp
            .results
            .into_iter()
            .map(|r| r.division)
            .filter(|d| chamber.map(|c| d.house.house_code == c).unwrap_or(true))
            .filter(|d| {
                debate_section
                    .map(|sec| {
                        d.debate
                            .as_ref()
                            .map(|deb| deb.debate_section == sec)
                            .unwrap_or(false)
                    })
                    .unwrap_or(true)
            });
        all_divisions.extend(filtered);

        if count == 0 || all_divisions.len() as u64 >= total {
            break;
        }
        skip += count;
    }

    Ok(all_divisions)
}
