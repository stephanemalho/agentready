import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { ReportActions, LAST_REPORT_KEY } from "@/components/ReportActions";
import { LastReportLink } from "@/components/LastReportLink";

afterEach(() => { cleanup(); sessionStorage.clear(); vi.restoreAllMocks(); });

it("stores the last report and opens all details for printing", () => {
  const print = vi.spyOn(window, "print").mockImplementation(() => {});
  render(<article><ReportActions id={42} /><details><summary>Criteria</summary><p>Evidence</p></details></article>);
  expect(sessionStorage.getItem(LAST_REPORT_KEY)).toBe("42");
  const details = screen.getByText("Criteria").parentElement as HTMLDetailsElement;
  expect(details.open).toBe(false);
  fireEvent.click(screen.getByRole("button", { name: /save as pdf/i }));
  expect(details.open).toBe(true);
  expect(print).toHaveBeenCalledOnce();
  fireEvent(window, new Event("afterprint"));
  expect(details.open).toBe(false);
});

it("links back to the last report stored in this session", () => {
  sessionStorage.setItem(LAST_REPORT_KEY, "42");
  render(<LastReportLink />);
  expect(screen.getByRole("link", { name: /last report/i }).getAttribute("href")).toBe("/scans/42");
});
