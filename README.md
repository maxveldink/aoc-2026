# Advent of Code 2026

Solutions for [Advent of Code 2026](https://adventofcode.com/2026) in Rust, with Lean 4 proofs/models added alongside.

## Structure

- `src/lib.rs` — Shared input helpers (`read_input`, `input_path`)
- `src/bin/dayXX.rs` — Per-day binaries (`part1`, `part2`, and unit tests)
- `inputs/dayXX.txt` — Personal puzzle inputs (gitignored)

## Running Locally

```powershell
# Paste your input into inputs/day01.txt, then run:
cargo run --bin day01

# Run tests for Day 1:
cargo test --bin day01

# Lint and format checks:
cargo clippy --all-targets
cargo fmt --check
```

## Commit Workflow

- Initial commit: workspace, tooling dotfiles, and Day 1 stub
- Per day: one commit for Part 1, one commit for Part 2 (plus Lean 4 module)
