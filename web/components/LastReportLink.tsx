"use client";

import Link from "next/link";
import { useSyncExternalStore } from "react";
import { LAST_REPORT_KEY } from "@/components/ReportActions";

function readLastReport(): string | null {
  try {
    const value = sessionStorage.getItem(LAST_REPORT_KEY);
    return value && /^\d+$/.test(value) ? value : null;
  } catch { return null; }
}

function subscribe() { return () => {}; }

export function LastReportLink() {
  const id = useSyncExternalStore(subscribe, readLastReport, () => null);
  return id ? <p className="mt-3 text-left text-sm print:hidden"><Link href={`/scans/${id}`} className="text-primary underline-offset-4 hover:underline">Return to your last report</Link></p> : null;
}
