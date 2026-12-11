// Search + status filter for the download list (pure; unit-tested).

import type { DownloadCard } from "../types";

export type StatusFilter = "all" | "active" | "waiting" | "done" | "failed";

export const FILTERS: { id: StatusFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "active", label: "Active" },
  { id: "waiting", label: "Waiting" },
  { id: "done", label: "Completed" },
  { id: "failed", label: "Failed" },
];

const ACTIVE = new Set(["downloading", "starting", "extracting", "muxing"]);
const WAITING = new Set(["queued", "held", "scheduled", "paused"]);
const FAILED = new Set(["error", "interrupted", "canceled"]);

/** Which bucket a card's status falls into (anything unknown counts as active). */
export function bucketOf(status: string): Exclude<StatusFilter, "all"> {
  if (status === "complete") return "done";
  if (FAILED.has(status)) return "failed";
  if (WAITING.has(status)) return "waiting";
  if (ACTIVE.has(status)) return "active";
  return "active";
}

/** Cards matching the status filter and a case-insensitive file-name query. */
export function filterCards(cards: DownloadCard[], filter: StatusFilter, query: string): DownloadCard[] {
  const q = query.trim().toLowerCase();
  return cards.filter(
    (c) =>
      (filter === "all" || bucketOf(c.status) === filter) &&
      (q === "" || c.fileName.toLowerCase().includes(q)),
  );
}

/** How many cards each filter would show (for the chip badges). */
export function filterCounts(cards: DownloadCard[]): Record<StatusFilter, number> {
  const counts: Record<StatusFilter, number> = { all: cards.length, active: 0, waiting: 0, done: 0, failed: 0 };
  for (const c of cards) counts[bucketOf(c.status)] += 1;
  return counts;
}
