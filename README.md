# AgentReady

A Rust CLI for repository analysis and coding-agent harness readiness checks.

AgentReady checks whether a project is understandable for developers and ready to be worked on by coding-agent harnesses such as Codex, Claude Code, and Gemini CLI. It scans local repositories or public GitHub repositories.

AgentReady is local-first by design. Local scans read files on disk, respect `.gitignore`, and never touch the network. Only explicit `github:owner/repo` or GitHub URL targets call the GitHub API, and no AI service is ever called.

## Quick Start

```bash
cargo run -- scan .
cargo run -- scan . --format json
cargo run -- doctor .
cargo run -- harness .
```

## Commands

```bash
# Markdown report
agentready scan /path/to/repo

# JSON report
agentready scan /path/to/repo --format json

# Write a report to disk
agentready scan /path/to/repo --output agentready-report.md

# Compact health summary
agentready doctor /path/to/repo

# Multi-harness readiness report
agentready harness /path/to/repo

# Harness-specific readiness checks
agentready harness /path/to/repo --harness codex
agentready harness /path/to/repo --harness claude
agentready harness /path/to/repo --harness gemini

# JSON readiness report
agentready harness /path/to/repo --format json

# Scan a public GitHub repository without cloning it
agentready harness github:owner/repo
agentready harness https://github.com/owner/repo
agentready scan github:owner/repo --format json
```

GitHub targets use the GitHub REST API. Set the optional `GITHUB_TOKEN`
environment variable to raise the API rate limit; its value is never printed.

JSON reports include source metadata so downstream tools can store where a scan
came from. Local scans report `"provider": "local"`. GitHub scans report
`"provider": "github"` plus owner, repository, default branch, and commit SHA
when GitHub provides it.

## Current Signals

The first version detects:

- Rust projects through `Cargo.toml`
- Node.js projects through `package.json`
- Python projects through `pyproject.toml` or `requirements.txt`
- Go projects through `go.mod`
- Docker usage through `Dockerfile`
- GitHub Actions through `.github/workflows/`
- multi-harness coding-agent setup through `AGENTS.md`, `CLAUDE.md`, and `GEMINI.md`
- basic health checks for README, `.gitignore`, CI, license, and tests

## Harness Readiness

`agentready harness` checks whether a repository has the files and conventions needed for serious multi-agent work:

- canonical `AGENTS.md`
- shared rules under `docs/agent-rules/`
- shared workflows under `docs/skills/`
- preflight and main-sync scripts
- CI branch policy workflow
- Codex `.codex/config.toml` and `.agents/skills/*/SKILL.md`
- Claude `CLAUDE.md`, `.claude/settings.json`, and `.claude/rules/`
- Gemini `GEMINI.md`, `.gemini/settings.json`, `.gemini/agents/`, and `.gemini/commands/`

Every check is backed by a stable rule ID (for example `shared.agents_md.exists` or `gemini.settings.context_agents`) with a severity (`info`, `low`, `medium`, `high`), evidence paths, an official-doc source, and remediation guidance for warnings and failures. These fields appear in both the Markdown and JSON reports, so the JSON output can be consumed as a stable contract.

The readiness report validates project files and configuration only. AgentReady does not run, call, or embed any AI model.

## Development

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --workspace

# The CI also runs security audits (cargo-audit), code coverage (cargo-tarpaulin),
# and dogfoods the harness command on the repository itself.
```

## SaaS API Server

The `server/` crate exposes the same readiness engine over HTTP for the hosted version (see `docs/ROADMAP.md`, Phase 4):

```bash
# Run locally (defaults to port 8080)
cargo run -p agentready-server

# Scan a public GitHub repository
curl -s -X POST localhost:8080/api/scans \
  -H 'Content-Type: application/json' \
  -d '{"target": "github:owner/repo"}'

# Scan history (requires DATABASE_URL)
curl -s localhost:8080/api/repositories/owner/repo/scans
curl -s localhost:8080/api/scans/1
```

The API only accepts GitHub targets; local paths are rejected.

Set `DATABASE_URL` (Postgres) to enable scan history: scans are then stored
with their commit SHA, score, and findings. Without it the server runs
stateless and history endpoints answer 503.

## Agent Workflow

This repository uses a multi-harness agent template. `AGENTS.md` is the canonical source of truth, and harness-specific files for Codex, Claude Code, and Gemini CLI should reference the shared project rules instead of duplicating them.

Agents never create branches. Each active branch belongs to one harness, whose coordinator may run multiple native agents or subagents with non-overlapping file ownership:

```txt
agent/codex/bootstrap/repolens-cli
agent/claude/bootstrap/repolens-cli
agent/gemini/bootstrap/repolens-cli
```

The human maintainer reviews and merges to `main`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this project by you, as defined in the Apache-2.0 license,
shall be dual licensed as above, without any additional terms or conditions.

### Maturity levels (experimental, method v1)

Harness reports include a separate `maturity` assessment. The existing score and
checks retain their original meaning; historical scores remain comparable. The
overall maturity is the highest level achieved by any selected harness, so a
single-agent repository is not required to configure all three. Per-harness
criteria and evidence are included in Markdown and JSON.

- **Unconfigured**: no non-empty root instruction file for that harness.
- **Basic**: a non-empty `AGENTS.md` (Codex), `CLAUDE.md` (Claude), or
  `GEMINI.md` (Gemini).
- **Advanced**: Basic, plus a discoverable skill with non-empty name, description
  and body, a non-empty harness-specific agent definition, and no evaluated
  instruction, valid skill or role file over 300 lines.
- **Factory**: Advanced, plus recognizable test-command and agent handoff or
  sequence references in those files.

Claude rule files and Claude/Gemini hook settings are also reported as optional observations. Hooks are never executed or fully validated, and their absence does not affect maturity.

The 300-line threshold and text matching are heuristics, not vendor requirements.
This assessment checks static evidence only; it does not execute hooks, tests or
agents, validate full skill syntax, or prove that instructions work. Codex skills
are sought under `.agents/skills`, Claude skills under `.claude/skills`, and
Gemini skills under `.gemini/skills` and `.agents/skills`. The legacy score can
still penalize absent harnesses and repository-specific conventions; use the
per-harness maturity to assess a single-agent repository.
