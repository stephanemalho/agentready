use serde::Serialize;

use super::{HarnessFilter, HarnessName};
use crate::analyzer::RepositorySnapshot;

/// Versioned, conservative evidence of repository configuration, not agent performance.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct MaturityReport {
    pub version: u8,
    pub level: MaturityLevel,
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
    pub evidence: Vec<String>,
    pub recommendation: &'static str,
}

fn criterion(
    id: &'static str,
    evidence: Vec<String>,
    recommendation: &'static str,
) -> MaturityCriterion {
    MaturityCriterion {
        id,
        met: !evidence.is_empty(),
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

fn skill_valid(content: &str) -> bool {
    let mut parts = content.splitn(3, "---");
    if parts.next().is_none_or(|prefix| !prefix.trim().is_empty()) {
        return false;
    }
    let Some(frontmatter) = parts.next() else {
        return false;
    };
    if parts.next().is_none_or(|body| body.trim().is_empty()) {
        return false;
    }
    ["name:", "description:"].iter().all(|key| {
        frontmatter.lines().any(|line| {
            line.trim()
                .strip_prefix(key)
                .is_some_and(|value| !value.trim().is_empty())
        })
    })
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
    let level = harnesses
        .iter()
        .map(|h| h.level)
        .max()
        .unwrap_or(MaturityLevel::Unconfigured);
    MaturityReport {
        version: 1,
        level,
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
                && snapshot.read_file(&path).is_ok_and(|s| skill_valid(&s))
            {
                skills.push(path);
            }
        }
    }
    skills.sort();
    skills.dedup();
    let roles = readable(
        snapshot,
        snapshot
            .files_under(role_dir)
            .into_iter()
            .filter(|p| p.ends_with(".md") || p.ends_with(".toml")),
    );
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
    let criteria = vec![
        criterion(
            "instructions",
            instructions,
            "Add a non-empty harness instruction file.",
        ),
        criterion(
            "skills",
            skills,
            "Add a discoverable skill with name, description and instructions.",
        ),
        criterion(
            "roles",
            roles,
            "Add a non-empty harness-specific agent definition.",
        ),
        criterion(
            "concise",
            concise_evidence,
            "Keep evaluated instruction, skill and role files at or below 300 lines.",
        ),
        criterion(
            "verification",
            verification,
            "Document a recognizable test command in agent instructions, a skill, or a role.",
        ),
        criterion(
            "orchestration",
            orchestration,
            "Document agent roles and a sequence or handoff in agent instructions, a skill, or a role.",
        ),
    ];
    let basic = criteria[0].met;
    let advanced = basic && criteria[1].met && criteria[2].met && criteria[3].met;
    let factory = advanced && criteria[4].met && criteria[5].met;
    let level = if factory {
        MaturityLevel::Factory
    } else if advanced {
        MaturityLevel::Advanced
    } else if basic {
        MaturityLevel::Basic
    } else {
        MaturityLevel::Unconfigured
    };
    let observations = observe_configuration(snapshot, harness);
    HarnessMaturity {
        harness,
        level,
        criteria,
        observations,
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
        fs::write(root.join(".claude/agents/reviewer.md"), "Review changes.\n").unwrap();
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
        assert_eq!(scan().level, MaturityLevel::Advanced);
        fs::write(
            root.join("CLAUDE.md"),
            "Run cargo test. Agent handoff follows review.\n",
        )
        .unwrap();
        assert_eq!(scan().level, MaturityLevel::Factory);
        fs::write(root.join("CLAUDE.md"), "line\n".repeat(301)).unwrap();
        assert_eq!(scan().level, MaturityLevel::Basic);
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
        fs::write(root.join(".gemini/agents/reviewer.md"), "Review\n").unwrap();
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
