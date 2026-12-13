export type ExampleSection = {
  title: string;
  path: string;
  explanation: string;
  content: string;
};

export type HarnessExample = {
  name: string;
  org: string;
  glyph: string;
  tone: "claude" | "codex" | "gemini";
  summary: string;
  tree: string;
  docs: string;
  sections: ExampleSection[];
};

const skill = `---
name: review-changes
description: Review a change for correctness and missing tests.
---

# Review changes

1. Read the diff and relevant project rules.
2. Look for regressions and missing tests.
3. Report findings with file paths and evidence.`;

const projectDocs = `├── docs/
│   ├── PRD.md
│   ├── architecture.md
│   ├── adr/0001-architecture.md
│   └── agent-journal.md
├── src/
├── tests/`;

const documentation: ExampleSection = {
  title: "Project docs & tests",
  path: "docs/architecture.md",
  explanation: "Keep the product brief, architectural decisions, handoff notes and tests in discoverable locations. Adapt the files to your project.",
  content: `# Architecture

- Product requirements: docs/PRD.md
- Decisions and trade-offs: docs/adr/
- Recent handoffs: docs/agent-journal.md
- Application code: src/
- Automated tests: tests/`,
};

export const harnessExamples: HarnessExample[] = [
  {
    name: "Claude Code", org: "Anthropic", glyph: "C", tone: "claude",
    summary: "Project memory, scoped rules, skills and specialist agents live in Claude's project paths.",
    tree: `project/\n├── CLAUDE.md\n${projectDocs}\n└── .claude/\n    ├── rules/testing.md\n    ├── skills/review-changes/SKILL.md\n    ├── agents/reviewer.md\n    └── agents/tester.md`,
    docs: "https://code.claude.com/docs/en/memory",
    sections: [
      { title: "Project instructions", path: "CLAUDE.md", explanation: "Keep the entry point concise: map tasks to the project documentation, rules, skills and specialist roles.", content: `# Project map\n\n- Understand the product: read docs/PRD.md.\n- Explore the architecture: read docs/architecture.md and docs/adr/.\n- Check recent handoffs: read docs/agent-journal.md.\n- Change source files: consult .claude/rules/testing.md.\n- Review changes: use .claude/skills/review-changes/SKILL.md.\n- Delegate a review when appropriate: see .claude/agents/reviewer.md.\n- Testing specialist: see .claude/agents/tester.md and tests/.` },
      documentation,
      { title: "Scoped rule", path: ".claude/rules/testing.md", explanation: "The paths frontmatter limits this rule to matching files.", content: `---\npaths:\n  - "src/**/*.ts"\n---\n\n# Testing\n\nAdd tests for behavior changes. Run npm test before handoff.` },
      { title: "Skill", path: ".claude/skills/review-changes/SKILL.md", explanation: "A skill describes when to use a repeatable workflow and how to carry it out.", content: skill },
      { title: "Testing agent", path: ".claude/agents/tester.md", explanation: "Use a focused testing specialist when delegation is appropriate. It should report what it ran and any failures.", content: `---\nname: tester\ndescription: Check changes with the relevant automated tests.\n---\n\nRead the project testing rules and inspect tests/. Run the relevant tests and report commands, results, and gaps.` },
      { title: "Specialist agent", path: ".claude/agents/reviewer.md", explanation: "A subagent has a focused role and reports its findings back to the main agent.", content: `---\nname: reviewer\ndescription: Review changes for bugs and missing tests.\n---\n\nReview the diff. Report actionable findings with file paths.\nDo not edit files.` },
    ],
  },
  {
    name: "Codex", org: "OpenAI", glyph: "X", tone: "codex",
    summary: "AGENTS.md provides project instructions; shared-format skills and optional roles have their own locations.",
    tree: `project/\n├── AGENTS.md\n${projectDocs}\n├── src/AGENTS.md\n├── .agents/skills/review-changes/SKILL.md\n└── .codex/\n    ├── config.toml\n    ├── agents/reviewer.toml\n    └── agents/tester.toml`,
    docs: "https://developers.openai.com/codex/guides/agents-md",
    sections: [
      { title: "Project instructions", path: "AGENTS.md", explanation: "Codex discovers AGENTS.md files along the path to the working directory. Keep instructions specific and actionable.", content: `# Project map\n\n- Understand the product: read docs/PRD.md.\n- Explore the architecture: read docs/architecture.md and docs/adr/.\n- Check recent handoffs: read docs/agent-journal.md.\n- Change source files: consult src/AGENTS.md.\n- Review changes: use .agents/skills/review-changes/SKILL.md.\n- For a specialist reviewer, see .codex/config.toml.\n- Testing specialist: see .codex/agents/tester.toml and tests/.` },
      documentation,
      { title: "Directory rules", path: "src/AGENTS.md", explanation: "A nested AGENTS.md adds instructions for work in that directory.", content: `# Source rules\n\n- Keep functions focused and document public interfaces.\n- Add tests when behavior changes.` },
      { title: "Skill", path: ".agents/skills/review-changes/SKILL.md", explanation: "Codex can discover this reusable workflow from the project skills directory.", content: skill },
      { title: "Testing agent", path: ".codex/config.toml + .codex/agents/tester.toml", explanation: "Register a focused testing role before delegating work to it.", content: `# .codex/config.toml\n[agents.tester]\ndescription = "Check changes with relevant automated tests"\nconfig_file = "agents/tester.toml"\n\n# .codex/agents/tester.toml\ndeveloper_instructions = "Inspect tests/, run relevant tests, and report commands and results."` },
      { title: "Specialist agent", path: ".codex/config.toml + .codex/agents/reviewer.toml", explanation: "Register a role in config.toml and point it to a role configuration file.", content: `# .codex/config.toml\n[agents.reviewer]\ndescription = "Review changes for bugs and missing tests"\nconfig_file = "agents/reviewer.toml"\n\n# .codex/agents/reviewer.toml\ndeveloper_instructions = "Review the diff and report findings with file paths."` },
    ],
  },
  {
    name: "Gemini CLI", org: "Google", glyph: "G", tone: "gemini",
    summary: "GEMINI.md supplies context; Gemini can discover project skills and specialist agents.",
    tree: `project/\n├── GEMINI.md\n${projectDocs}\n├── src/GEMINI.md\n└── .gemini/\n    ├── skills/review-changes/SKILL.md\n    ├── agents/reviewer.md\n    └── agents/tester.md`,
    docs: "https://geminicli.com/docs/core/subagents/",
    sections: [
      { title: "Project instructions", path: "GEMINI.md", explanation: "Use this entry point as a map to project documentation and task-specific guidance.", content: `# Project map\n\n- Understand the product: read docs/PRD.md.\n- Explore the architecture: read docs/architecture.md and docs/adr/.\n- Check recent handoffs: read docs/agent-journal.md.\n- Change source files: consult src/GEMINI.md.\n- Review changes: use .gemini/skills/review-changes/SKILL.md.\n- For a specialist reviewer, see .gemini/agents/reviewer.md.\n- Testing specialist: see .gemini/agents/tester.md and tests/.` },
      documentation,
      { title: "Directory instructions", path: "src/GEMINI.md", explanation: "Use a nested context file for guidance specific to a part of the project.", content: `# Source rules\n\n- Keep functions focused and document public interfaces.\n- Add tests when behavior changes.` },
      { title: "Skill", path: ".gemini/skills/review-changes/SKILL.md", explanation: "Gemini also documents .agents/skills as an alternative discovery location.", content: skill },
      { title: "Testing agent", path: ".gemini/agents/tester.md", explanation: "A testing specialist can inspect existing tests and report its validation results.", content: `---\nname: tester\ndescription: Check changes with the relevant automated tests.\n---\n\nInspect tests/. Run the relevant tests and report commands, results, and gaps.` },
      { title: "Specialist agent", path: ".gemini/agents/reviewer.md", explanation: "A Markdown definition gives the specialist a name, purpose and focused instructions.", content: `---\nname: reviewer\ndescription: Review changes for bugs and missing tests.\n---\n\nReview the diff. Report actionable findings with file paths.\nDo not edit files.` },
    ],
  },
];
