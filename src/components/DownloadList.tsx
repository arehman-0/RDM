import { useState } from "react";
import type { DownloadCard as Card } from "../types";
import { FILTERS, filterCards, filterCounts, type StatusFilter } from "../lib/filter";
import { DownloadCard, type CardCommand } from "./DownloadCard";
import { EmptyState } from "./EmptyState";

export function DownloadList({
  cards,
  onCommand,
  onClearCompleted,
}: {
  cards: Card[];
  onCommand: (card: Card, cmd: CardCommand) => void;
  onClearCompleted: () => void;
}) {
  const [filter, setFilter] = useState<StatusFilter>("all");
  const [query, setQuery] = useState("");
  const counts = filterCounts(cards);
  const shown = filterCards(cards, filter, query);

  return (
    <main className="dashboard">
      {cards.length > 0 && (
        <div className="dashboard-tools">
          <input
            className="dir-input list-search"
            type="search"
            placeholder="Search downloads"
            aria-label="Search downloads"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            spellCheck={false}
          />
          {FILTERS.map((f) => (
            <button
              key={f.id}
              className={`linklike filter-chip${filter === f.id ? " on" : ""}`}
              aria-pressed={filter === f.id}
              onClick={() => setFilter(f.id)}
            >
              {f.label} ({counts[f.id]})
            </button>
          ))}
          {cards.some((c) => c.status === "complete" || c.status === "canceled") && (
            <button className="linklike" onClick={onClearCompleted}>
              Clear completed
            </button>
          )}
        </div>
      )}
      {cards.length === 0 && <EmptyState />}
      {cards.length > 0 && shown.length === 0 && (
        <p className="list-empty">No downloads match your search or filter.</p>
      )}
      {shown.map((card) => (
        <DownloadCard key={card.id} card={card} onCommand={onCommand} />
      ))}
    </main>
  );
}
