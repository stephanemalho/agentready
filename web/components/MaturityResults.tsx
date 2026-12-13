import { harnessLabels } from "@/components/display";
import type { MaturityReport } from "@/lib/contract";

const labels: Record<string, string> = {
  instructions: "Project instructions",
  skills: "Reusable skills",
  roles: "Specialist roles",
  concise: "Concise files",
  verification: "Test guidance",
  orchestration: "Agent handoff guidance (optional)",
  rules: "Project rules",
  documentation: "Project documentation",
  tests: "Automated test files",
};

export function MaturityResults({ maturity }: { maturity: MaturityReport }) {
  return (
    <section className="space-y-4 rounded-lg border bg-card p-6">
      <div className="space-y-2">
        <p className="font-mono text-xs font-semibold uppercase text-primary">Experimental · method v{maturity.version}</p>
        <h2 className="text-xl font-bold">Agent maturity: <span className="capitalize">{maturity.level}</span></h2>
        {maturity.configured_harnesses !== undefined && maturity.configured_harnesses >= 2 && <p className="text-sm font-semibold text-primary">Multi-agent support · {maturity.configured_harnesses} agents configured</p>}
        <p className="text-sm leading-6 text-muted-foreground">{maturity.version >= 2 ? "The highest score among the selected agents determines the badge. Static evidence only; agents and tests are not run." : "This earlier maturity assessment is separate from the legacy score and does not run agents or tests."}</p>
      </div>
      <div className="divide-y">
        {maturity.harnesses.map((item) => (
          <details key={item.harness} className="py-4">
            <summary className="cursor-pointer font-semibold">{harnessLabels[item.harness]} · <span className="capitalize">{item.level}</span>{item.score !== undefined && ` · ${item.score}/100`}</summary>
            <ul className="mt-3 space-y-3 text-sm">
              {item.criteria.map((criterion) => (
                <li key={criterion.id}>
                  <span className="font-medium">{criterion.met ? "✓" : "○"} {labels[criterion.id] ?? criterion.id}{criterion.points !== undefined && ` · ${criterion.met && item.score !== 0 ? criterion.points : 0}/${criterion.points} pts`}</span>
                  <p className="mt-1 break-words text-muted-foreground">{criterion.met ? criterion.evidence.join(", ") : criterion.recommendation}</p>
                </li>
              ))}
            </ul>
            {item.observations && item.observations.length > 0 && (
              <div className="mt-4 space-y-2 border-t pt-3 text-sm text-muted-foreground">
                {item.observations.map((observation) => (
                  <p key={observation.id}><span className="font-medium capitalize text-foreground">{observation.id}: </span>{observation.message} {observation.evidence.join(", ")}</p>
                ))}
              </div>
            )}
          </details>
        ))}
      </div>
    </section>
  );
}
