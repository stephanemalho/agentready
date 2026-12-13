import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, it } from "vitest";

import { MaturityResults } from "@/components/MaturityResults";

afterEach(cleanup);

it("shows levels, criteria and optional observations", () => {
  render(<MaturityResults maturity={{
    version: 1, level: "basic", harnesses: [{
      harness: "claude", level: "basic", criteria: [
        { id: "skills", met: false, evidence: [], recommendation: "Add a skill." },
      ], observations: [{ id: "hooks", status: "not_configured", evidence: [], message: "Hooks are optional." }],
    }],
  }} />);
  expect(screen.getByText(/Agent maturity:/)).toBeDefined();
  expect(screen.getByText(/Claude Code/)).toBeDefined();
  expect(screen.getByText("Add a skill.")).toBeDefined();
  expect(screen.getByText(/Hooks are optional/)).toBeDefined();
});
