import Link from "next/link";
import { ArrowUpRight } from "lucide-react";

export function InstallCallout() {
  return (
    <section className="relative isolate overflow-hidden border-t bg-background px-5 py-20 sm:py-24">
      <div className="mx-auto w-full max-w-6xl">
        <div className="relative overflow-hidden rounded-lg border bg-card/80 px-5 py-14 text-center sm:px-10 sm:py-20">
          <div className="absolute inset-0 -z-10 bg-agent-atmosphere" />
          <p className="mb-4 font-mono text-sm font-bold uppercase text-primary">
            Get started
          </p>
          <h2 className="mx-auto max-w-4xl text-balance text-4xl font-bold leading-tight text-foreground sm:text-5xl">
            See how ready your repository is.
          </h2>
          <p className="mx-auto mt-5 max-w-xl text-lg leading-8 text-muted-foreground">
            Paste the URL of a public GitHub repository above to get a readiness report.
            No installation is needed.
          </p>
          <Link
            href="#top"
            className="mt-10 inline-flex h-11 items-center gap-2 rounded-lg bg-primary px-5 text-sm font-semibold text-primary-foreground transition-colors hover:bg-primary/80 hover:text-primary-foreground hover:no-underline"
          >
            Scan a repository
            <ArrowUpRight aria-hidden="true" className="size-4" />
          </Link>
        </div>
        <div className="mx-auto mt-12 max-w-3xl rounded-lg border bg-card/70 p-6 sm:p-8">
          <p className="font-mono text-xs font-bold uppercase text-primary">For developers · optional</p>
          <h3 className="mt-3 text-xl font-bold">Prefer the command line?</h3>
          <p className="mt-3 text-sm leading-6 text-muted-foreground">With Rust and Cargo installed, install the published CLI from crates.io. You do not need to clone AgentReady. Then scan a repository already on your computer, or pass a public GitHub target.</p>
          <pre className="mt-5 overflow-x-auto rounded-lg border bg-background p-4 text-sm leading-7 text-foreground"><code>{`cargo install agentready
agentready harness /path/to/your-project
agentready harness github:owner/repo`}</code></pre>
        </div>
      </div>
    </section>
  );
}
