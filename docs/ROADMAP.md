# AgentReady Roadmap

This roadmap is the product source of truth for planned AgentReady evolution.

Agents must read this file before planning or implementing product, CLI, report, SaaS, GitHub, or roadmap-related work. Keep changes incremental, offline-safe by default, and aligned with the current Rust CLI architecture.

## Product North Star

AgentReady helps teams verify whether their repositories are ready for reliable coding-agent workflows across Codex, Claude Code, Gemini CLI, and future harnesses.

The CLI remains the open-source core. Future SaaS work should reuse the same analysis engine instead of creating separate business logic.

## Non-Negotiable Principles

- AgentReady must not run, call, or embed AI models.
- Local CLI scans must remain deterministic, offline, and safe by default.
- SaaS scans must request the minimum GitHub permissions needed to read repository files.
- The same readiness rules must power CLI and SaaS reports.
- Reports must provide evidence paths for every check.
- Missing files or weak configuration should appear as findings, not runtime crashes.
- Secrets, token values, private keys, and full sensitive file contents must never be printed.
- New external dependencies must be justified in PR summaries.

## Phase 1: CLI Harness Readiness Core

Status: done.

Goal: make the local CLI a reliable harness-readiness checker for repositories.

Required capabilities:

- `agentready harness <path>` produces Markdown readiness reports.
- `agentready harness <path> --format json` produces machine-readable reports.
- `--harness codex|claude|gemini` filters harness-specific checks.
- Shared checks validate `AGENTS.md`, `docs/agent-rules/`, `docs/skills/`, sync scripts, and CI branch policy.
- Codex checks validate `.codex/config.toml` and `.agents/skills/*/SKILL.md`.
- Claude checks validate `CLAUDE.md`, `.claude/settings.json`, `.claude/rules/`, and absence of committed local settings.
- Gemini checks validate `GEMINI.md`, `.gemini/settings.json`, `.gemini/agents/`, and `.gemini/commands/`.

Exit criteria:

- CLI report works against AgentReady itself.
- JSON output is stable enough for a web API.
- Unit and integration tests cover pass/fail/warn readiness behavior.
- README documents `scan`, `doctor`, and `harness`.

## Phase 2: Rule Catalog And Findings Model

Status: done.

Goal: turn readiness checks into a reusable rule catalog with stable finding IDs.

Required capabilities:

- Introduce stable rule IDs, for example `shared.agents_md.exists`, `codex.skills.present`, `gemini.settings.context_agents`.
- Add finding severity: `info`, `low`, `medium`, `high`.
- Add finding status: `pass`, `warn`, `fail`.
- Add remediation text for warnings and failures.
- Add official-doc source URLs per rule.
- Keep JSON schema additive and backward-compatible.

Exit criteria:

- Every readiness check has a stable ID.
- Reports show title, severity, status, evidence, source, and remediation.
- Existing CLI output remains readable.

## Phase 3: GitHub Repository Source

Status: done. Published as `agentready` 0.1.0 on crates.io on 2026-07-04.

Goal: allow AgentReady logic to analyze a GitHub repository without requiring a local checkout.

Required capabilities:

- Must: add an open-source `LICENSE` file before the project gains visibility (MIT or Apache-2.0; dual MIT/Apache-2.0 is the Rust ecosystem standard). It is currently the only `agentready doctor` warning on this repository and blocks open-source adoption.
- Introduce a repository source abstraction, for example `RepositorySource`.
- Keep `LocalRepositorySource` for CLI filesystem scans.
- Add `GitHubRepositorySource` behind a new module or crate boundary.
- Fetch repository tree and selected file contents through GitHub APIs.
- Avoid downloading full repositories when only readiness files are needed.
- Handle missing files, rate limits, private repositories, and large repositories gracefully.

Suggested CLI shape:

```bash
agentready harness github:owner/repo
agentready harness https://github.com/owner/repo
```

Exit criteria:

- Public GitHub repos can be scanned from a URL.
- Local and GitHub sources produce the same report shape.
- Network access is explicit and never used by ordinary local scans.
- Must: the CLI is published on crates.io once Phase 3 is stable, so `cargo install agentready` works before the SaaS launch. It is the natural free distribution channel and builds product credibility ahead of Phase 4.

## Phase 4: SaaS MVP For Public Repositories

Status: in progress. Hosting decision: Next.js on Vercel, Rust API (`server/`) on Render free tier, Postgres on Neon. No keep-alive cron: the web client wakes the API on page visit and shows its status (header dot, scan form disabled while waking).

Goal: build a web UI where users paste a public GitHub repository URL and receive a readiness report.

Required capabilities:

- Web form accepts GitHub repository URL.
- Backend validates owner/repo input.
- Backend runs the AgentReady readiness engine against GitHub repository files.
- UI displays global score, per-harness score, findings, evidence, and recommendations.
- Scans are stored with timestamp and source commit SHA when available.
- Users can rescan manually.

Core readiness already available: CLI JSON reports expose structured source
metadata (`provider`, GitHub owner/repo, default branch, and commit SHA when
available) for future scan storage.

Suggested data entities:

- `Repository`: owner, name, provider, default branch, visibility.
- `Scan`: repository id, commit SHA, score, created timestamp, status.
- `Finding`: scan id, rule id, harness, severity, status, title, evidence, remediation.

Exit criteria:

- Public repo scan works without user login.
- Report UI is useful without raw JSON.
- Scan history displays at least score over time.

## Phase 5: GitHub App And Private Repositories

Status: planned.

Goal: support private repositories and automatic scans with a GitHub App.

Required capabilities:

- GitHub App with minimum repository contents read permission.
- Installation flow for selected repositories.
- Installation tokens handled server-side only.
- Webhook support for push and pull request events.
- Automatic scan on default branch push.
- Optional scan on pull requests.
- Clear UI showing which repositories are installed and when they were last scanned.

Exit criteria:

- Private repo scan works through GitHub App installation.
- Tokens are never exposed to the browser.
- Webhook scans are deduplicated and rate-limited.

## Phase 6: Team And Governance Features

Status: planned.

Goal: help teams maintain readiness over time.

Required capabilities:

- Organization-level dashboard.
- Readiness trends by repository.
- Required-readiness thresholds.
- Export reports as Markdown or JSON.
- Suggested PR checklist generated from findings.
- Optional badge endpoint for repository README.

Exit criteria:

- Teams can see which repositories are ready, drifting, or blocked.
- Reports are useful for review and governance.

## Deferred Ideas

These are intentionally not part of the near-term roadmap:

- Running AI models to interpret repositories.
- Automatic code changes from the SaaS UI.
- Secret scanning beyond conservative metadata/path checks.
- Full dependency vulnerability scanning.
- General-purpose static analysis.
- CI provider support beyond GitHub Actions.

These can be revisited after the harness-readiness product is stable.

## Agent Usage Rules

When implementing roadmap work:

- Start from the earliest incomplete phase unless the user explicitly chooses another phase.
- Keep each PR scoped to one phase or one coherent capability.
- Update this roadmap when a phase changes status or scope.
- Update README and agent rules when user-facing commands or product positioning changes.
- Do not introduce SaaS-specific code into the CLI core without a clear boundary.
- Do not add network access to existing local commands.

## Maturity Assessment (Experimental)

Method v2 computes one weighted score per harness and derives Basic, Advanced,
and Factory badges from it. The best selected harness determines the overall
score; historical v1 scores retain their original meaning. See the README for
the exact criteria, thresholds, and limitations. The web report and history
identify the method, while legacy checks remain informational.

Follow-up work: validate full skill metadata, imports, and hook commands without
executing repository code; assess configuration errors and alternative paths;
calibrate weights with representative repositories; and replace legacy checks
that assume AgentReady-specific conventions. A Factory badge is static evidence,
not proof that orchestration, tests, or production systems work.

## Public GitHub Scan Reliability And Safety (Planned)

Before broader public use, make GitHub scans reliable without requiring visitors
to sign in. The current GitHub source fetches repository metadata and a tree,
then reads selected files individually, so each scan can consume many requests.
Unauthenticated requests share the host IP's GitHub quota; authenticated quotas
are also finite and may be shared.

- Use a dedicated server-side identity with the minimum permissions required for
  public repositories. Never use a maintainer's broad personal token in a public
  service. Ensure public scans cannot use server credentials to access private
  repositories or expose their scan results.
- Cache completed public scan results by repository, exact commit SHA, and engine
  and scoring method version. Keep private data out of shared caches; handle
  visibility changes and invalidation explicitly.
- Reduce GitHub requests where practical, deduplicate concurrent scans, and
  measure requests per scan. Preserve deterministic, offline local scans.
- Enforce application-level request and concurrency limits. Respect GitHub
  primary and secondary rate limits and reset/retry headers; provide clear
  messages and retry timing without leaking credentials.
- Monitor quota and upstream errors. Test cache behavior, concurrency,
  visibility boundaries and rate-limit handling before launch.
- Separately design GitHub App installation, per-user authorization and private
  report access controls before enabling private repositories on the website.
