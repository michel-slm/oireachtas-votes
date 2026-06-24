// SPDX-License-Identifier: MPL-2.0

use chrono::NaiveDate;
use std::collections::HashMap;

use crate::api::{ApiParty, Division, Member, MemberVote};

// ── Member → party lookup ─────────────────────────────────────────────────────

pub struct MemberLookup {
    // memberCode -> all parties ever held in that membership (with date ranges)
    data: HashMap<String, Vec<ApiParty>>,
}

impl MemberLookup {
    pub fn build(members: &[Member]) -> Self {
        let mut data: HashMap<String, Vec<ApiParty>> = HashMap::new();
        for member in members {
            let parties: Vec<ApiParty> = member
                .memberships
                .iter()
                .flat_map(|w| w.membership.parties.iter().map(|pw| pw.party.clone()))
                .collect();
            data.insert(member.member_code.clone(), parties);
        }
        Self { data }
    }

    /// Returns (party_code, party_display_name) for a member on a given date.
    /// Falls back to the last party in the list if no date range matches exactly.
    pub fn lookup(&self, member_code: &str, date: NaiveDate) -> Option<(&str, &str)> {
        let parties = self.data.get(member_code)?;

        let by_date = parties.iter().find(|p| {
            let after_start = p.date_range.start.is_none_or(|s| s <= date);
            let before_end = p.date_range.end.is_none_or(|e| e >= date);
            after_start && before_end
        });

        by_date
            .or_else(|| parties.last())
            .map(|p| (p.party_code.as_str(), p.show_as.as_str()))
    }

    #[allow(dead_code)]
    pub fn len(&self) -> usize {
        self.data.len()
    }
}

// ── Aggregation ───────────────────────────────────────────────────────────────

enum VoteSide {
    Ta,
    Nil,
    Staon,
}

#[derive(Default, Debug)]
pub struct PartyVotes {
    pub ta: u32,
    pub nil: u32,
    pub staon: u32,
}

impl PartyVotes {
    pub fn total(&self) -> u32 {
        self.ta + self.nil + self.staon
    }
}

pub struct AggregateResult {
    pub counts: HashMap<String, PartyVotes>,
    /// partyCode -> display name
    pub party_names: HashMap<String, String>,
    /// memberCodes that couldn't be resolved to a party
    pub unresolved: Vec<String>,
    pub division_count: usize,
}

pub fn aggregate(divisions: &[Division], lookup: &MemberLookup) -> AggregateResult {
    let mut counts: HashMap<String, PartyVotes> = HashMap::new();
    let mut party_names: HashMap<String, String> = HashMap::new();
    let mut unresolved_set: std::collections::HashSet<String> = Default::default();

    for div in divisions {
        let date = div.date;

        let empty: Vec<MemberVote> = Vec::new();
        let ta_members = div
            .tallies
            .ta_votes
            .as_ref()
            .map_or(&empty[..], |t| &t.members);
        let nil_members = div
            .tallies
            .nil_votes
            .as_ref()
            .map_or(&empty[..], |t| &t.members);
        let staon_members = div
            .tallies
            .staon_votes
            .as_ref()
            .map_or(&empty[..], |t| &t.members);

        for (members, bucket) in [
            (ta_members, VoteSide::Ta),
            (nil_members, VoteSide::Nil),
            (staon_members, VoteSide::Staon),
        ] {
            for mv in members {
                match lookup.lookup(&mv.member.member_code, date) {
                    Some((code, name)) => {
                        party_names.insert(code.to_string(), name.to_string());
                        let entry = counts.entry(code.to_string()).or_default();
                        match bucket {
                            VoteSide::Ta => entry.ta += 1,
                            VoteSide::Nil => entry.nil += 1,
                            VoteSide::Staon => entry.staon += 1,
                        }
                    }
                    None => {
                        unresolved_set.insert(mv.member.member_code.clone());
                    }
                }
            }
        }
    }

    AggregateResult {
        counts,
        party_names,
        unresolved: unresolved_set.into_iter().collect(),
        division_count: divisions.len(),
    }
}

/// A single debate section's identity, used for grouped output.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DebateKey {
    pub section_id: String,
    pub title: String,
}

/// Aggregate votes grouped by debate section, preserving section order.
pub fn aggregate_by_debate(
    divisions: &[Division],
    lookup: &MemberLookup,
) -> Vec<(DebateKey, AggregateResult)> {
    use indexmap::IndexMap;

    let mut groups: IndexMap<String, (DebateKey, Vec<&Division>)> = IndexMap::new();

    for div in divisions {
        let key = match &div.debate {
            Some(d) => d.debate_section.clone(),
            None => "(no debate)".to_string(),
        };
        let title = div
            .debate
            .as_ref()
            .map(|d| d.show_as.clone())
            .unwrap_or_default();
        let entry = groups.entry(key.clone()).or_insert_with(|| {
            (
                DebateKey {
                    section_id: key,
                    title,
                },
                Vec::new(),
            )
        });
        entry.1.push(div);
    }

    groups
        .into_values()
        .map(|(key, divs)| {
            let owned: Vec<Division> = divs.into_iter().cloned().collect();
            let result = aggregate(&owned, lookup);
            (key, result)
        })
        .collect()
}
