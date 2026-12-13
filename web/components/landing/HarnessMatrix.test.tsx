import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";

import { HarnessMatrix } from "@/components/landing/HarnessMatrix";

afterEach(cleanup);

it("switches agent examples and file types", () => {
  render(<HarnessMatrix />);
  expect(screen.getByText("CLAUDE.md")).toBeDefined();
  fireEvent.click(screen.getByRole("button", { name: /Codex/ }));
  fireEvent.click(screen.getByRole("button", { name: "Skill" }));
  expect(screen.getByText(".agents/skills/review-changes/SKILL.md")).toBeDefined();
  fireEvent.click(screen.getByRole("button", { name: /Gemini CLI/ }));
  expect(screen.getByText("GEMINI.md")).toBeDefined();
  fireEvent.click(screen.getByRole("button", { name: "Specialist agent" }));
  expect(screen.getByText(".gemini/agents/reviewer.md")).toBeDefined();
});
