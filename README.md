# oireachtas-votes

Aggregate Dáil and Seanad votes by party affiliation — something the official
[Oireachtas votes page](https://www.oireachtas.ie/en/debates/votes/) maddeningly
does not provide.

Data is fetched from the public [Oireachtas API](https://api.oireachtas.ie/).

## Installation

```
cargo install oireachtas-votes
```

## Usage

### Tally votes over a date range

```
oireachtas-votes tally [--chamber dail|seanad] [--from YYYY-MM-DD] [--to YYYY-MM-DD]
```

### Group by debate section

```
oireachtas-votes tally --chamber dail --from 2026-06-17 --to 2026-06-17 --by-debate
```

### Filter to a specific debate

Paste the debate URL directly from oireachtas.ie:

```
oireachtas-votes tally --debate-url "https://www.oireachtas.ie/en/debates/debate/dail/2026-06-17/67/"
```

```
Dáil · 2026-06-17 · Health (Abolition of Three Day Wait Rule) (Amendment) Bill 2026: Second Stage (Resumed) [Private Members] (dbsect_67)
Divisions: 1

┌─────────────────────────────────┬────┬─────┬───────┬───────┐
│ Party                           ┆ Tá ┆ Níl ┆ Staon ┆ Total │
╞═════════════════════════════════╪════╪═════╪═══════╪═══════╡
│ Fianna Fáil                     ┆ 12 ┆ 30  ┆ 0     ┆ 42    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Sinn Féin                       ┆ 35 ┆ 0   ┆ 0     ┆ 35    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Fine Gael                       ┆ 11 ┆ 23  ┆ 0     ┆ 34    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Independent                     ┆ 2  ┆ 12  ┆ 0     ┆ 14    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Social Democrats                ┆ 12 ┆ 0   ┆ 0     ┆ 12    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Labour Party                    ┆ 10 ┆ 0   ┆ 0     ┆ 10    │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ People Before Profit-Solidarity ┆ 3  ┆ 0   ┆ 0     ┆ 3     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Independent Ireland             ┆ 0  ┆ 3   ┆ 0     ┆ 3     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Aontú                           ┆ 0  ┆ 2   ┆ 0     ┆ 2     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ Green Party                     ┆ 1  ┆ 0   ┆ 0     ┆ 1     │
├╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌┼╌╌╌╌╌┼╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌┤
│ TOTAL                           ┆ 86 ┆ 70  ┆ 0     ┆ 156   │
└─────────────────────────────────┴────┴─────┴───────┴───────┘
```

## Caching

Member data is cached at `~/.local/share/oireachtas-votes/members.json` to avoid
re-fetching on every run. Use `--refresh-cache` to update it.

## License

[Mozilla Public License 2.0](LICENSE.txt)
