# Changelog

## v0.1.0 (2026-06-24)

Initial release.

### Features

- `tally` command aggregates Dáil or Seanad divisions by party affiliation over
  a date range (`--chamber`, `--from`, `--to`)
- `--by-debate` groups results by debate section instead of one combined table
- `--debate-url` accepts an oireachtas.ie debate URL and filters to that section;
  the section number in the URL maps directly to the API's `dbsect_N` identifier
- Party tables for single-debate output include a TOTAL row
- Member data cached at `~/.local/share/oireachtas-votes/members.json` to avoid
  re-fetching on every run; `--refresh-cache` forces an update
- Date-range-aware party lookup handles members who changed party mid-term
