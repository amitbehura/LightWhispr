import { useState, useMemo, useCallback } from "react";
import { useHistory } from "../../hooks/useHistory";
import { HistoryEntryCard } from "./HistoryEntry";
import { EmptyState } from "./EmptyState";

export function HistoryPanel() {
  const { entries, loading, deleteEntry, clearHistory, copyEntry } = useHistory();
  const [search, setSearch] = useState("");
  const [expandedId, setExpandedId] = useState<string | null>(null);

  const filtered = useMemo(
    () =>
      search
        ? entries.filter((e) =>
            e.text.toLowerCase().includes(search.toLowerCase())
          )
        : entries,
    [search, entries]
  );

  const handleToggle = useCallback(
    (id: string) => setExpandedId((prev) => (prev === id ? null : id)),
    []
  );

  const handleCopy = useCallback(
    (id: string) => copyEntry(id),
    [copyEntry]
  );

  const handleDelete = useCallback(
    (id: string) => {
      deleteEntry(id);
      setExpandedId((prev) => (prev === id ? null : prev));
    },
    [deleteEntry]
  );

  if (loading) {
    return <div className="panel-loading">Loading...</div>;
  }

  return (
    <div className="history-panel">
      <div className="history-header">
        <div className="search-container">
          <svg className="search-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="11" cy="11" r="8" />
            <line x1="21" y1="21" x2="16.65" y2="16.65" />
          </svg>
          <input
            className="search-input"
            type="text"
            placeholder="Search transcriptions..."
            value={search}
            onChange={(e) => setSearch(e.target.value)}
          />
        </div>
        {entries.length > 0 && (
          <button className="clear-btn" onClick={clearHistory}>
            Clear all
          </button>
        )}
      </div>

      <div className="history-list">
        {filtered.length === 0 ? (
          <EmptyState hasEntries={entries.length > 0} />
        ) : (
          filtered.map((entry) => (
            <HistoryEntryCard
              key={entry.id}
              entry={entry}
              expanded={expandedId === entry.id}
              onToggle={() => handleToggle(entry.id)}
              onCopy={() => handleCopy(entry.id)}
              onDelete={() => handleDelete(entry.id)}
            />
          ))
        )}
      </div>
    </div>
  );
}
