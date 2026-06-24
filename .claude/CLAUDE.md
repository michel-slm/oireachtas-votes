# Project Guidelines

## Git

- Do not commit without explicit user confirmation — always ask before running `git commit`
- Always use `git commit -s` (sign-off) when committing. Add an `Assisted-by: Claude Code:<model-id>` trailer where `<model-id>` is the exact Claude model ID you are running as (e.g. `claude-sonnet-4-6`), per kernel and Fedora AI contribution policies. Do NOT add a `Co-Authored-By` trailer
- Always run `cargo fmt` before committing
- Commits must not introduce `cargo clippy` warnings or errors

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
