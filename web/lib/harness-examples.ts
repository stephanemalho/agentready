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

export const harnessExamples: HarnessExample[] = [
  {
    name: "Claude Code", org: "Anthropic", glyph: "C", tone: "claude",
    summary: "Project memory, scoped rules, skills and specialist agents live in Claude's project paths.",
    tree: `project/\n├── CLAUDE.md\n└── .claude/\n    ├── rules/testing.md\n    ├── skills/review-changes/SKILL.md\n    └── agents/reviewer.md`,
    docs: "https://code.claude.com/docs/en/memory",
    sections: [
      { title: "Project instructions", path: "CLAUDE.md", explanation: "Keep the entry point concise: describe the project, commands and rules that apply throughout the repository.", content: `# Project guide\n\n- Run \`npm test\` after changing behavior.\n- Keep application logic in src/.\n- Never commit secrets.` },
      { title: "Scoped rule", path: ".claude/rules/testing.md", explanation: "The paths frontmatter limits this rule to matching files.", content: `---\npaths:\n  - "src/**/*.ts"\n---\n\n# Testing\n\nAdd tests for behavior changes. Run npm test before handoff.` },
      { title: "Skill", path: ".claude/skills/review-changes/SKILL.md", explanation: "A skill describes when to use a repeatable workflow and how to carry it out.", content: skill },
      { title: "Specialist agent", path: ".claude/agents/reviewer.md", explanation: "A subagent has a focused role and reports its findings back to the main agent.", content: `---\nname: reviewer\ndescription: Review changes for bugs and missing tests.\n---\n\nReview the diff. Report actionable findings with file paths.\nDo not edit files.` },
    ],
  },
  {
    name: "Codex", org: "OpenAI", glyph: "X", tone: "codex",
    summary: "AGENTS.md provides project instructions; shared-format skills and optional roles have their own locations.",
    tree: `project/\n├── AGENTS.md\n├── src/AGENTS.md\n├── .agents/skills/review-changes/SKILL.md\n└── .codex/\n    ├── config.toml\n    └── agents/reviewer.toml`,
    docs: "https://developers.openai.com/codex/guides/agents-md",
    sections: [
      { title: "Project instructions", path: "AGENTS.md", explanation: "Codex discovers AGENTS.md files along the path to the working directory. Keep instructions specific and actionable.", content: `# Project guide\n\n- Run \`npm test\` after changing behavior.\n- Keep application logic in src/.\n- Never commit secrets.` },
      { title: "Directory rules", path: "src/AGENTS.md", explanation: "A nested AGENTS.md adds instructions for work in that directory.", content: `# Source rules\n\n- Keep functions focused and document public interfaces.\n- Add tests when behavior changes.` },
      { title: "Skill", path: ".agents/skills/review-changes/SKILL.md", explanation: "Codex can discover this reusable workflow from the project skills directory.", content: skill },
      { title: "Specialist agent", path: ".codex/config.toml + .codex/agents/reviewer.toml", explanation: "Register a role in config.toml and point it to a role configuration file.", content: `# .codex/config.toml\n[agents.reviewer]\ndescription = "Review changes for bugs and missing tests"\nconfig_file = "agents/reviewer.toml"\n\n# .codex/agents/reviewer.toml\ndeveloper_instructions = "Review the diff and report findings with file paths."` },
    ],
  },
  {
    name: "Gemini CLI", org: "Google", glyph: "G", tone: "gemini",
    summary: "GEMINI.md supplies context; Gemini can discover project skills and specialist agents.",
    tree: `project/\n├── GEMINI.md\n├── src/GEMINI.md\n└── .gemini/\n    ├── skills/review-changes/SKILL.md\n    └── agents/reviewer.md`,
    docs: "https://geminicli.com/docs/core/subagents/",
    sections: [
      { title: "Project instructions", path: "GEMINI.md", explanation: "Give Gemini project context, important commands and boundaries.", content: `# Project guide\n\n- Run \`npm test\` after changing behavior.\n- Keep application logic in src/.\n- Never commit secrets.` },
      { title: "Directory instructions", path: "src/GEMINI.md", explanation: "Use a nested context file for guidance specific to a part of the project.", content: `# Source rules\n\n- Keep functions focused and document public interfaces.\n- Add tests when behavior changes.` },
      { title: "Skill", path: ".gemini/skills/review-changes/SKILL.md", explanation: "Gemini also documents .agents/skills as an alternative discovery location.", content: skill },
      { title: "Specialist agent", path: ".gemini/agents/reviewer.md", explanation: "A Markdown definition gives the specialist a name, purpose and focused instructions.", content: `---\nname: reviewer\ndescription: Review changes for bugs and missing tests.\n---\n\nReview the diff. Report actionable findings with file paths.\nDo not edit files.` },
    ],
  },
];
