# Project Guidelines

## Git

- Do not commit without explicit user confirmation — always ask before running `git commit`
- Always use `git commit -s` (sign-off) when committing. Add an `Assisted-by: Claude Code:<model-id>` trailer where `<model-id>` is the exact Claude model ID you are running as (e.g. `claude-sonnet-4-6`), per kernel and Fedora AI contribution policies. Do NOT add a `Co-Authored-By` trailer
- Always run `cargo fmt` before committing
- Commits must not introduce `cargo clippy` warnings or errors
- Before committing, check `git status` for untracked files that should be staged (e.g. `Cargo.lock` after dependency changes)

## Changelog

- Changelog entries for released versions are immutable — never edit them. Add new work to an `## Unreleased` section at the top of `CHANGELOG.md`. At release time, rename `Unreleased` to the version number
- When a CHANGELOG entry covers a breaking change, the section heading must end with `(breaking)` and the body must enumerate what broke — renamed/removed items, changed CLI flags, altered output format — plus a one-line migration hint

## Releases

Release checklist (in order):

1. Verify `git status` is clean — no uncommitted changes
2. Review the `## Unreleased` section in `CHANGELOG.md`; rename it to the version (e.g. `## v0.2.0`)
3. Update `version` in `Cargo.toml` and commit (`Cargo.lock` too)
4. Publish to crates.io: `cargo publish`
5. Tag: `git tag -s -F <msg-file> v<version>` — write the message to a temp file first (see format below); pass via `-F` so formatting survives and no lines start with `#`
6. Push: `git push --follow-tags`

### Tag message format

GitHub renders the tag message on the release page. Keep it plain text — **no Markdown** (`**bold**`, `[link](url)`, `##` headings are not rendered). Structure:

```
v0.2.0

- One bullet per significant feature or fix, leading with the headline
- Use plain `-` markers; keep each bullet to one line where possible

Full details:
https://github.com/michel-slm/oireachtas-votes/blob/v0.2.0/CHANGELOG.md#v020
```

- First line: the tag name alone (`v0.2.0`) — git's subject/body convention; GitHub uses it as the release title
- Blank line, then bullets
- Blank line, then a plain `Full details:` URL to the anchored CHANGELOG entry
- Always use `git tag -s` (GPG-signed)

## Code Style

- Every source file must start with `// SPDX-License-Identifier: MPL-2.0`
- CLI help text must not exceed 80 characters per line

## Testing

- Always ask the user to test changes before committing
- Tests must not reach the external network — use `wiremock` for HTTP mocking so `cargo test` can pass in offline packaging sandboxes (Koji, Debian buildds). Gate any test that needs a live endpoint behind `#[ignore]`
- Always write corresponding tests when adding or modifying features

## Documentation

- New user-facing features must be documented in `README.md` (usage examples, sample output)
- Technical choices — API quirks, design decisions, data model notes — go in `DEVELOPMENT.md`

## License

MPL-2.0. Every source file must carry the SPDX header above.
