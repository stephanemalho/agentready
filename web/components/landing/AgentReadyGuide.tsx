import Link from "next/link";
import { ArrowDown } from "lucide-react";

export function AgentReadyGuide() {
  return (
    <section className="border-t bg-muted/30 px-5 py-20 sm:py-24">
      <article className="mx-auto grid w-full max-w-6xl gap-8 lg:grid-cols-[0.8fr_1.2fr] lg:gap-16">
        <div>
          <p className="font-mono text-sm font-bold uppercase text-primary">
            Build for collaboration
          </p>
          <h2 className="mt-4 max-w-md text-balance text-4xl font-bold leading-tight text-foreground sm:text-5xl">
            Give your agents a place to start.
          </h2>
        </div>
        <div className="max-w-2xl space-y-5 text-lg leading-8 text-muted-foreground">
          <p>
            An agent works better when it can find the context your team already
            knows: how the project is organized, which commands to run, and
            which boundaries to respect. Keeping those instructions in the
            repository makes them easier to share and maintain.
          </p>
          <p>
            Skills and predefined workflows turn recurring tasks into reusable
            instructions. Instead of rewriting the same long prompt every time,
            you can ask for a focused task or invoke a skill, while the agent
            consults the guidance relevant to the work.
          </p>
          <p>
            A clear structure helps agents find the right information, but it
            does not replace review: adapt the instructions to your project and
            check the results. Explore the examples below to see how to get
            started with each agent.
          </p>
          <Link
            href="#harnesses"
            className="inline-flex h-11 items-center gap-2 rounded-lg bg-primary px-5 text-sm font-semibold text-primary-foreground transition-colors hover:bg-primary/80 hover:text-primary-foreground hover:no-underline"
          >
            Explore project examples
            <ArrowDown aria-hidden="true" className="size-4" />
          </Link>
        </div>
      </article>
    </section>
  );
}
