"use client";

import Link from "next/link";
import { useEffect } from "react";
import { ArrowLeft, Download } from "lucide-react";

export const LAST_REPORT_KEY = "agentready:last-report";

export function ReportActions({ id }: { id: number }) {
  useEffect(() => {
    try { sessionStorage.setItem(LAST_REPORT_KEY, String(id)); } catch { /* Storage is optional. */ }
  }, [id]);

  function printReport() {
    const closed = Array.from(document.querySelectorAll<HTMLDetailsElement>("article details:not([open])"));
    closed.forEach((element) => { element.open = true; });
    window.addEventListener("afterprint", () => {
      closed.forEach((element) => { element.open = false; });
    }, { once: true });
    window.print();
  }

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 print:hidden">
      <Link href="/" className="inline-flex items-center gap-2 rounded-lg border px-4 py-2 text-sm font-medium text-foreground hover:bg-muted hover:text-foreground hover:no-underline">
        <ArrowLeft aria-hidden="true" className="size-4" /> Back to scan
      </Link>
      <button type="button" onClick={printReport} className="inline-flex items-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-semibold text-primary-foreground hover:bg-primary/80">
        <Download aria-hidden="true" className="size-4" /> Save as PDF
      </button>
      <p className="w-full text-xs text-muted-foreground">Choose “Save as PDF” in your browser’s print dialog.</p>
    </div>
  );
}
