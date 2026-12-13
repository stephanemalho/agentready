"use client";

import { useState } from "react";
import { ChevronRight, ExternalLink, FolderTree } from "lucide-react";

import { harnessToneClasses } from "@/components/display";
import { TerminalWindow } from "@/components/landing/TerminalWindow";
import { harnessExamples } from "@/lib/harness-examples";

export function HarnessMatrix() {
  const [selected, setSelected] = useState(0);
  const [section, setSection] = useState(0);
  const example = harnessExamples[selected];
  const file = example.sections[section];

  return (
    <section className="relative isolate overflow-hidden border-t bg-background px-5 py-20 sm:py-24">
      <div className="absolute inset-0 -z-10 bg-agent-atmosphere" />
      <div className="mx-auto w-full max-w-6xl">
        <p id="harnesses" className="mb-3 scroll-mt-16 font-mono text-sm font-bold uppercase text-primary">Harnesses</p>
        <h2 className="max-w-3xl text-balance text-4xl font-bold leading-tight text-foreground sm:text-5xl">
          Every major agent.<span className="block">One clear starting point.</span>
        </h2>
        <p className="mt-6 max-w-2xl text-lg leading-8 text-muted-foreground">
          Choose an agent to explore an example project structure and learn how its instructions, skills and specialist roles fit together.
        </p>
        <div className="mt-10 grid min-w-0 gap-8 lg:grid-cols-[0.8fr_1.2fr]">
          <div className="space-y-3" aria-label="Choose an agent">
            {harnessExamples.map((harness, index) => (
              <button key={harness.name} type="button" aria-pressed={selected === index}
                onClick={() => { setSelected(index); setSection(0); }}
                className={`group flex w-full min-w-0 items-center gap-3 rounded-lg border p-4 text-left text-foreground transition-colors hover:bg-muted/50 ${selected === index ? "border-primary bg-primary/10" : "bg-card/80"}`}>
                <span className={`grid size-9 shrink-0 place-items-center rounded-lg border text-xs font-black ${harnessToneClasses[harness.tone]}`}>{harness.glyph}</span>
                <span className="min-w-0 flex-1"><span className="block text-sm font-semibold">{harness.name}</span><span className="block text-xs text-muted-foreground">{harness.org}</span></span>
                <ChevronRight aria-hidden="true" className="size-4 shrink-0 text-muted-foreground" />
              </button>
            ))}
            <div className="rounded-lg border bg-card/80 p-5">
              <p className="flex items-center gap-2 text-sm font-semibold"><FolderTree aria-hidden="true" className="size-4 text-primary" /> Example structure</p>
              <pre className="mt-4 overflow-x-auto text-xs leading-6 text-muted-foreground">{example.tree}</pre>
            </div>
          </div>
          <div className="min-w-0 space-y-4">
            <p className="text-sm leading-6 text-muted-foreground">{example.summary}</p>
            <div className="flex flex-wrap gap-2" aria-label="Example file types">
              {example.sections.map((item, index) => (
                <button key={item.title} type="button" aria-pressed={section === index} onClick={() => setSection(index)}
                  className={`rounded-md border px-3 py-2 text-xs font-semibold text-foreground transition-colors hover:bg-muted ${section === index ? "border-primary bg-primary/10" : "bg-card/80"}`}>
                  {item.title}
                </button>
              ))}
            </div>
            <p className="text-sm leading-6 text-muted-foreground">{file.explanation}</p>
            <TerminalWindow title={file.path}>
              <pre className="overflow-x-auto whitespace-pre-wrap break-words text-xs leading-6 text-foreground">{file.content}</pre>
            </TerminalWindow>
            <p className="text-xs leading-5 text-muted-foreground">Illustrative starting points: adapt commands and permissions to your project.</p>
            <a href={example.docs} target="_blank" rel="noreferrer" className="inline-flex items-center gap-1 text-sm font-semibold text-primary hover:underline">
              Read official documentation <ExternalLink aria-hidden="true" className="size-3" />
            </a>
          </div>
        </div>
      </div>
    </section>
  );
}
