use serde::Serialize;

use super::{HarnessFilter, HarnessName};
use crate::analyzer::RepositorySnapshot;

/// Versioned, conservative evidence of repository configuration, not agent performance.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MaturityReport {
    pub version: u8,
    pub level: MaturityLevel,
    pub score: u8,
    pub configured_harnesses: u8,
    pub harnesses: Vec<HarnessMaturity>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum MaturityLevel {
    Unconfigured,
    Basic,
    Advanced,
    Factory,
}

impl MaturityLevel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unconfigured => "Unconfigured",
            Self::Basic => "Basic",
            Self::Advanced => "Advanced",
            Self::Factory => "Factory",
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct HarnessMaturity {
    pub harness: HarnessName,
    pub level: MaturityLevel,
    pub score: u8,
    pub criteria: Vec<MaturityCriterion>,
    pub observations: Vec<MaturityObservation>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MaturityObservation {
    pub id: &'static str,
    pub status: &'static str,
    pub evidence: Vec<String>,
    pub message: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MaturityCriterion {
    pub id: &'static str,
    pub met: bool,
    pub points: u8,
    pub evidence: Vec<String>,
    pub recommendation: &'static str,
}

fn criterion(
    id: &'static str,
    points: u8,
    evidence: Vec<String>,
    recommendation: &'static str,
) -> MaturityCriterion {
    MaturityCriterion {
        id,
        met: !evidence.is_empty(),
        points,
        evidence,
        recommendation,
    }
}

fn readable(snapshot: &RepositorySnapshot, paths: impl IntoIterator<Item = String>) -> Vec<String> {
    paths
        .into_iter()
        .filter(|path| snapshot.read_file(path).is_ok_and(|s| !s.trim().is_empty()))
        .collect()
}

fn frontmatter_valid(content: &str) -> bool {
    let mut lines = content.lines();
    if lines.next().map(str::trim) != Some("---") {
        return false;
    }
    let mut name = None;
    let mut description = None;
    let mut closed = false;
    for line in lines.by_ref() {
        if line.trim() == "---" {
            closed = true;
            break;
        }
        if let Some(value) = line.strip_prefix("name:") {
            name = Some(value.trim().trim_matches(['\"', '\'']));
        }
        if let Some(value) = line.strip_prefix("description:") {
            description = Some(value.trim().trim_matches(['\"', '\'']));
        }
    }
    let valid_name = name.is_some_and(|v| {
        !v.is_empty()
            && v.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    });
    let valid_description = description.is_some_and(|v| !v.is_empty() && v != "|" && v != ">");
    closed && valid_name && valid_description && lines.any(|line| !line.trim().is_empty())
}

fn role_files(snapshot: &RepositorySnapshot, harness: HarnessName, dir: &str) -> Vec<String> {
    let files = snapshot.files_under(dir);
    match harness {
        HarnessName::Claude | HarnessName::Gemini => files
            .into_iter()
            .filter(|path| {
                path.ends_with(".md")
                    && snapshot
                        .read_file(path)
                        .is_ok_and(|content| frontmatter_valid(&content))
            })
            .collect(),
        HarnessName::Codex => {
            let roles = snapshot
                .read_file(".codex/config.toml")
                .ok()
                .and_then(|content| toml::from_str::<toml::Value>(&content).ok())
                .and_then(|config| {
                    config
                        .get("agents")
                        .and_then(toml::Value::as_table)
                        .cloned()
                });
            files
                .into_iter()
                .filter(|path| {
                    path.ends_with(".toml")
                        && snapshot
                            .read_file(path)
                            .is_ok_and(|content| toml::from_str::<toml::Value>(&content).is_ok())
                        && roles.as_ref().is_some_and(|roles| {
                            roles.values().any(|role| {
                                role.get("config_file")
                                    .and_then(toml::Value::as_str)
                                    .is_some_and(|config_path| {
                                        format!(".codex/{config_path}") == *path
                                    })
                            })
                        })
                })
                .collect()
        }
        HarnessName::Shared => Vec::new(),
    }
}

pub fn evaluate(snapshot: &RepositorySnapshot, filter: HarnessFilter) -> MaturityReport {
    let harnesses = [HarnessName::Codex, HarnessName::Claude, HarnessName::Gemini]
        .into_iter()
        .filter(|h| {
            matches!(
                (filter, h),
                (HarnessFilter::All, _)
                    | (HarnessFilter::Codex, HarnessName::Codex)
                    | (HarnessFilter::Claude, HarnessName::Claude)
                    | (HarnessFilter::Gemini, HarnessName::Gemini)
            )
        })
        .map(|h| evaluate_harness(snapshot, h))
        .collect::<Vec<_>>();
    let score = harnesses.iter().map(|h| h.score).max().unwrap_or(0);
    let level = level_from_score(score);
    MaturityReport {
        version: 2,
        level,
        score,
        configured_harnesses: harnesses.iter().filter(|h| h.score > 0).count() as u8,
        harnesses,
    }
}

fn evaluate_harness(snapshot: &RepositorySnapshot, harness: HarnessName) -> HarnessMaturity {
    let (instruction, skill_dirs, role_dir) = match harness {
        HarnessName::Codex => ("AGENTS.md", &[".agents/skills"][..], ".codex/agents"),
        HarnessName::Claude => ("CLAUDE.md", &[".claude/skills"][..], ".claude/agents"),
        HarnessName::Gemini => (
            "GEMINI.md",
            &[".gemini/skills", ".agents/skills"][..],
            ".gemini/agents",
        ),
        HarnessName::Shared => unreachable!(),
    };
    let instructions = readable(snapshot, [instruction.to_string()]);
    let mut skills = Vec::new();
    for dir in skill_dirs {
        for path in snapshot.files_under(dir) {
            if path.ends_with("/SKILL.md")
                && snapshot
                    .read_file(&path)
                    .is_ok_and(|s| frontmatter_valid(&s))
            {
                skills.push(path);
            }
        }
    }
    skills.sort();
    skills.dedup();
    let roles = role_files(snapshot, harness, role_dir);
    let mut context_files = instructions.clone();
    context_files.extend(skills.iter().cloned());
    context_files.extend(roles.iter().cloned());
    let concise = !context_files.is_empty()
        && context_files.iter().all(|p| {
            snapshot
                .read_file(p)
                .is_ok_and(|s| s.lines().count() <= 300)
        });
    let concise_evidence = if concise {
        context_files.clone()
    } else {
        Vec::new()
    };
    let verification = context_files
        .iter()
        .filter(|p| {
            snapshot.read_file(p).is_ok_and(|s| {
                let s = s.to_lowercase();
                [
                    "cargo test",
                    "npm test",
                    "npm run test",
                    "pnpm test",
                    "pytest",
                    "go test",
                    "scripts/test",
                    "run tests",
                ]
                .iter()
                .any(|term| s.contains(term))
            })
        })
        .cloned()
        .collect();
    let orchestration = context_files
        .iter()
        .filter(|p| {
            snapshot.read_file(p).is_ok_and(|s| {
                let s = s.to_lowercase();
                (s.contains("agent") || s.contains("role"))
                    && (s.contains("sequence") || s.contains("sequential") || s.contains("handoff"))
            })
        })
        .cloned()
        .collect();
    let rules = match harness {
        HarnessName::Claude => readable(
            snapshot,
            snapshot
                .files_under(".claude/rules")
                .into_iter()
                .filter(|p| p.ends_with(".md") && !p.ends_with("/README.md")),
        ),
        HarnessName::Codex => readable(snapshot, ["AGENTS.md".to_string()]),
        HarnessName::Gemini => readable(snapshot, ["GEMINI.md".to_string()]),
        HarnessName::Shared => Vec::new(),
    };
    let documentation = snapshot
        .files
        .iter()
        .filter(|p| p.as_str() == "README.md" || (p.starts_with("docs/") && p.ends_with(".md")))
        .cloned()
        .collect();
    let tests = snapshot
        .files
        .iter()
        .filter(|p| {
            p.starts_with("tests/")
                || p.contains("/tests/")
                || p.ends_with(".test.ts")
                || p.ends_with(".test.tsx")
                || p.ends_with("_test.go")
                || p.starts_with("test_")
        })
        .cloned()
        .collect();
    let criteria = vec![
        criterion(
            "instructions",
            20,
            instructions,
            "Add a non-empty harness instruction file.",
        ),
        criterion(
            "skills",
            20,
            skills,
            "Add a discoverable skill with name, description and instructions.",
        ),
        criterion(
            "roles",
            0,
            roles,
            "Add a valid, discoverable harness-specific agent definition.",
        ),
        criterion(
            "concise",
            10,
            concise_evidence,
            "Keep evaluated instruction, skill and role files at or below 300 lines.",
        ),
        criterion(
            "verification",
            5,
            verification,
            "Document a recognizable test command in agent instructions, a skill, or a role.",
        ),
        criterion(
            "rules",
            15,
            rules,
            "Add discoverable project rules for the selected agent.",
        ),
        criterion(
            "documentation",
            15,
            documentation,
            "Add project documentation such as README.md or docs/*.md.",
        ),
        criterion("tests", 15, tests, "Add automated tests to the repository."),
        criterion(
            "orchestration",
            0,
            orchestration,
            "Document agent roles and a sequence or handoff in agent instructions, a skill, or a role.",
        ),
    ];
    // A project must have an entry point before any other evidence counts.
    let score = if criteria[0].met {
        criteria
            .iter()
            .filter(|item| item.met)
            .map(|item| item.points)
            .sum()
    } else {
        0
    };
    let level = level_from_score(score);
    let observations = observe_configuration(snapshot, harness);
    HarnessMaturity {
        harness,
        level,
        score,
        criteria,
        observations,
    }
}

fn level_from_score(score: u8) -> MaturityLevel {
    match score {
        0 => MaturityLevel::Unconfigured,
        1..=64 => MaturityLevel::Basic,
        65..=89 => MaturityLevel::Advanced,
        _ => MaturityLevel::Factory,
    }
}

fn observe_configuration(
    snapshot: &RepositorySnapshot,
    harness: HarnessName,
) -> Vec<MaturityObservation> {
    let (settings, rules_dir) = match harness {
        HarnessName::Claude => (Some(".claude/settings.json"), Some(".claude/rules")),
        HarnessName::Gemini => (Some(".gemini/settings.json"), None),
        HarnessName::Codex => (None, None),
        HarnessName::Shared => unreachable!(),
    };
    let mut observations = Vec::new();
    if let Some(dir) = rules_dir {
        let rules = readable(
            snapshot,
            snapshot
                .files_under(dir)
                .into_iter()
                .filter(|p| p.ends_with(".md") && !p.ends_with("/README.md")),
        );
        let present = !rules.is_empty();
        observations.push(MaturityObservation {
            id: "rules",
            status: if present { "present" } else { "not_configured" },
            evidence: rules,
            message: if present {
                "Non-empty Claude rule files were found; applicability and quality require review."
            } else {
                "No Claude-specific rule files found; rules are optional."
            },
        });
    }
    if let Some(path) = settings {
        let result = snapshot
            .read_file(path)
            .ok()
            .map(|s| serde_json::from_str::<serde_json::Value>(&s));
        let (status, message) = match result {
            None if snapshot.has_file(path) => (
                "unavailable",
                "Settings could not be read; hooks could not be assessed.",
            ),
            None => (
                "not_configured",
                "No project settings found; hooks are optional.",
            ),
            Some(Err(_)) => (
                "invalid",
                "Settings are not valid JSON; hooks could not be assessed.",
            ),
            Some(Ok(value)) if !value.is_object() => (
                "invalid",
                "Settings must be a JSON object; hooks could not be assessed.",
            ),
            Some(Ok(value)) => match value.get("hooks") {
                None | Some(serde_json::Value::Null) => {
                    ("not_configured", "No hooks configured; hooks are optional.")
                }
                Some(serde_json::Value::Object(hooks)) if hooks.is_empty() => {
                    ("not_configured", "No hooks configured; hooks are optional.")
                }
                Some(serde_json::Value::Object(_)) => (
                    "present",
                    "Hook configuration found; commands are not executed or validated.",
                ),
                Some(_) => ("invalid", "Hooks must be configured as a JSON object."),
            },
        };
        observations.push(MaturityObservation {
            id: "hooks",
            status,
            evidence: if snapshot.has_file(path) {
                vec![path.to_string()]
            } else {
                vec![]
            },
            message,
        });
    }
    observations
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{RepositoryTarget, load_snapshot};
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn badge_boundaries_follow_score() {
        assert_eq!(level_from_score(0), MaturityLevel::Unconfigured);
        assert_eq!(level_from_score(1), MaturityLevel::Basic);
        assert_eq!(level_from_score(64), MaturityLevel::Basic);
        assert_eq!(level_from_score(65), MaturityLevel::Advanced);
        assert_eq!(level_from_score(89), MaturityLevel::Advanced);
        assert_eq!(level_from_score(90), MaturityLevel::Factory);
        assert_eq!(level_from_score(100), MaturityLevel::Factory);
    }

    #[test]
    fn missing_instructions_never_gets_a_score() {
        let repo = tempdir().unwrap();
        let root = repo.path();
        fs::create_dir_all(root.join(".agents/skills/check")).unwrap();
        fs::write(
            root.join(".agents/skills/check/SKILL.md"),
            "---\nname: check\ndescription: Check work\n---\nCheck it.\n",
        )
        .unwrap();
        let report = evaluate(&snapshot_of(root), HarnessFilter::Codex);
        assert_eq!(report.score, 0);
        assert_eq!(report.level, MaturityLevel::Unconfigured);
    }

    #[test]
    fn one_configured_harness_can_reach_full_score_without_multi_agent_bonus() {
        let repo = tempdir().unwrap();
        let root = repo.path();
        fs::write(root.join("AGENTS.md"), "# Rules\nRun cargo test.\n").unwrap();
        fs::write(root.join("README.md"), "# Documentation\n").unwrap();
        fs::create_dir_all(root.join("tests")).unwrap();
        fs::write(root.join("tests/example.rs"), "// tests\n").unwrap();
        fs::create_dir_all(root.join(".agents/skills/check")).unwrap();
        fs::write(
            root.join(".agents/skills/check/SKILL.md"),
            "---\nname: check\ndescription: Check work\n---\nCheck it.\n",
        )
        .unwrap();
        let report = evaluate(&snapshot_of(root), HarnessFilter::All);
        assert_eq!(report.score, 100);
        assert_eq!(report.level, MaturityLevel::Factory);
        assert_eq!(report.configured_harnesses, 1);
        assert_eq!(
            report
                .harnesses
                .iter()
                .find(|h| h.harness == HarnessName::Codex)
                .unwrap()
                .score,
            100
        );
    }

    #[test]
    fn levels_follow_evidence_for_one_harness() {
        let repo = tempdir().unwrap();
        let root = repo.path();
        let scan = || {
            evaluate(
                &load_snapshot(&RepositoryTarget::Local(root.to_path_buf())).unwrap(),
                HarnessFilter::Claude,
            )
        };
        assert_eq!(scan().level, MaturityLevel::Unconfigured);
        fs::write(root.join("CLAUDE.md"), "Project instructions\n").unwrap();
        assert_eq!(scan().level, MaturityLevel::Basic);
        fs::create_dir_all(root.join(".agents/skills/review")).unwrap();
        fs::write(
            root.join(".agents/skills/review/SKILL.md"),
            "---\nname: review\ndescription: Review changes\n---\nReview the changes.\n",
        )
        .unwrap();
        fs::create_dir_all(root.join(".claude/agents")).unwrap();
        fs::write(
            root.join(".claude/agents/reviewer.md"),
            "---\nname: reviewer\ndescription: Review changes\n---\nReview changes.\n",
        )
        .unwrap();
        assert_eq!(
            scan().level,
            MaturityLevel::Basic,
            "Claude must not count Codex skills"
        );
        fs::create_dir_all(root.join(".claude/skills/review")).unwrap();
        fs::write(
            root.join(".claude/skills/review/SKILL.md"),
            "---\nname: review\ndescription: Review changes\n---\nReview the changes.\n",
        )
        .unwrap();
        fs::create_dir_all(root.join(".claude/rules")).unwrap();
        fs::write(root.join(".claude/rules/testing.md"), "Test changes.").unwrap();
        fs::write(root.join("README.md"), "Project documentation.").unwrap();
        assert_eq!(scan().level, MaturityLevel::Advanced);
        fs::create_dir_all(root.join("tests")).unwrap();
        fs::write(root.join("tests/example.rs"), "// tests").unwrap();
        fs::write(
            root.join("CLAUDE.md"),
            "Run cargo test. Agent handoff follows review.\n",
        )
        .unwrap();
        assert_eq!(scan().level, MaturityLevel::Factory);
        fs::write(root.join("CLAUDE.md"), "line\n".repeat(301)).unwrap();
        assert_eq!(scan().level, MaturityLevel::Advanced);
    }

    #[test]
    fn roles_require_valid_metadata_and_codex_registration() {
        let repo = tempdir().unwrap();
        let root = repo.path();
        fs::create_dir_all(root.join(".codex/agents")).unwrap();
        fs::write(root.join("AGENTS.md"), "Project instructions").unwrap();
        fs::write(
            root.join(".codex/agents/reviewer.toml"),
            "developer_instructions = \"Review changes\"\n",
        )
        .unwrap();
        fs::write(root.join(".codex/config.toml"), "").unwrap();
        let scan = || evaluate(&snapshot_of(root), HarnessFilter::Codex);
        assert!(
            !scan().harnesses[0]
                .criteria
                .iter()
                .find(|c| c.id == "roles")
                .unwrap()
                .met
        );
        fs::write(
            root.join(".codex/config.toml"),
            "[agents.reviewer]\nconfig_file = \"agents/reviewer.toml\"\n",
        )
        .unwrap();
        assert!(
            scan().harnesses[0]
                .criteria
                .iter()
                .find(|c| c.id == "roles")
                .unwrap()
                .met
        );
        fs::write(root.join(".codex/agents/reviewer.toml"), "invalid = [").unwrap();
        assert!(
            !scan().harnesses[0]
                .criteria
                .iter()
                .find(|c| c.id == "roles")
                .unwrap()
                .met
        );
    }

    #[test]
    fn hooks_and_rules_are_optional_observations() {
        let repo = tempdir().unwrap();
        let root = repo.path();
        fs::write(root.join("CLAUDE.md"), "Instructions\n").unwrap();
        fs::create_dir_all(root.join(".claude/rules")).unwrap();
        fs::write(root.join(".claude/rules/testing.md"), "Test changes.\n").unwrap();
        fs::write(
            root.join(".claude/settings.json"),
            "{\"hooks\": {\"PostToolUse\": []}}",
        )
        .unwrap();
        let report = evaluate(&snapshot_of(root), HarnessFilter::Claude);
        assert_eq!(report.level, MaturityLevel::Basic);
        assert!(
            report.harnesses[0]
                .observations
                .iter()
                .any(|o| o.id == "rules" && o.status == "present")
        );
        assert!(
            report.harnesses[0]
                .observations
                .iter()
                .any(|o| o.id == "hooks" && o.status == "present")
        );
        fs::write(root.join(".claude/settings.json"), "{ invalid").unwrap();
        let report = evaluate(&snapshot_of(root), HarnessFilter::Claude);
        assert!(
            report.harnesses[0]
                .observations
                .iter()
                .any(|o| o.id == "hooks" && o.status == "invalid")
        );
    }

    fn snapshot_of(path: &std::path::Path) -> RepositorySnapshot {
        load_snapshot(&RepositoryTarget::Local(path.to_path_buf())).unwrap()
    }

    #[test]
    fn gemini_accepts_shared_skill_but_rejects_malformed_skill() {
        let repo = tempdir().unwrap();
        let root = repo.path();
        fs::write(root.join("GEMINI.md"), "Instructions\n").unwrap();
        fs::create_dir_all(root.join(".agents/skills/check")).unwrap();
        fs::create_dir_all(root.join(".gemini/agents")).unwrap();
        fs::write(
            root.join(".gemini/agents/reviewer.md"),
            "---\nname: reviewer\ndescription: Review changes\n---\nReview changes.\n",
        )
        .unwrap();
        let skill = root.join(".agents/skills/check/SKILL.md");
        fs::write(&skill, "# Not a valid skill\n").unwrap();
        let scan = || {
            evaluate(
                &load_snapshot(&RepositoryTarget::Local(root.to_path_buf())).unwrap(),
                HarnessFilter::Gemini,
            )
        };
        assert_eq!(scan().level, MaturityLevel::Basic);
        fs::write(
            skill,
            "---\nname: check\ndescription: Check work\n---\nCheck it.\n",
        )
        .unwrap();
        assert_eq!(scan().level, MaturityLevel::Advanced);
    }
}
