# Web Client Data Contract

## Source Of Truth

The Rust engine's JSON output is the single source of truth. TypeScript types and Zod schemas in `web/lib/contract.ts` mirror it exactly; the front-end never invents fields.

Producers (do not change without updating both sides in the same PR):

- `POST /api/scans` → `{ target, scan_id?, analysis, harness }` (`server/src/lib.rs::ScanResponse`)
- `GET /api/repositories/{owner}/{repo}/scans` → `ScanSummary[]` (`server/src/store.rs`)
- `GET /api/scans/{id}` → `StoredScan` with `report = { analysis, harness }` (`server/src/store.rs`)

Key shapes (see `src/harness/mod.rs` and `src/analyzer/mod.rs` for the Rust originals):

- `HarnessCheck`: `harness` (`shared|codex|claude|gemini`), `id` (stable rule id), `severity` (`info|low|medium|high`), `status` (`pass|warn|fail`), `title`, `message`, `evidence[]`, `source`, `remediation?`
- `HarnessReadinessReport`: `root`, `score` (0-100), `summary {passed, warnings, failed}`, `checks[]`
- `RepoAnalysis.source`: `provider` (`local|github`), `owner?`, `repo?`, `default_branch?`, `commit_sha?`

## Validation Policy

- Every API response is parsed with the matching Zod schema before use; a mismatch throws early with a clear error instead of rendering garbage.
- The contract is additive (roadmap Phase 2 rule): unknown extra fields must not break parsing (`.passthrough()` where sensible), and removed/renamed fields are a breaking change requiring a synchronized PR.

## Score Algorithm

Method v2 scores the evidence for each harness in the Rust engine. The report's
`score` and maturity badge use the highest selected harness score; the points,
evidence, and version are included under `maturity`. The web UI displays those
values without recalculating them. See the README for weights and thresholds.
The legacy check counts are diagnostic and do not determine v2 scores.

Stored reports from before v2 retain their original score. Scan history includes
`score_method` (`legacy` or `maturity_v2`) so the UI distinguishes them; the
field is optional in the client for compatibility with older servers. For
legacy reports only, `web/lib/score.ts` still computes historical per-harness
scores from pass/warn/fail counts.
