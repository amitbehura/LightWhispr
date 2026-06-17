import type { HistoryEntry } from "../../types";

interface Props {
  entry: HistoryEntry;
  expanded: boolean;
  onToggle: () => void;
  onCopy: () => void;
  onDelete: () => void;
}

function formatRelativeTime(isoString: string): string {
  const now = Date.now();
  const then = new Date(isoString).getTime();
  const diff = Math.floor((now - then) / 1000);

  if (diff < 60) return "just now";
  if (diff < 3600) return `${Math.floor(diff / 60)}m ago`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}h ago`;
  if (diff < 172800) return "yesterday";
  return new Date(isoString).toLocaleDateString(undefined, {
    month: "short",
    day: "numeric",
  });
}

function formatDuration(secs: number): string {
  if (secs < 60) return `${Math.round(secs)}s`;
  return `${Math.floor(secs / 60)}m ${Math.round(secs % 60)}s`;
}

export function HistoryEntryCard({
  entry,
  expanded,
  onToggle,
  onCopy,
  onDelete,
}: Props) {
  const preview =
    entry.text.length > 100 ? entry.text.slice(0, 100) + "..." : entry.text;

  return (
    <div className={`history-entry ${expanded ? "expanded" : ""}`}>
      <div className="history-entry-main" onClick={onToggle}>
        <p className="history-entry-text">
          {expanded ? entry.text : preview}
        </p>
        <div className="history-entry-meta">
          <span className="meta-time">
            {formatRelativeTime(entry.timestamp)}
          </span>
          <span className="meta-duration">
            {formatDuration(entry.duration_secs)}
          </span>
        </div>
      </div>
      <div className="history-entry-actions">
        <button className="action-btn" onClick={onCopy} title="Copy to clipboard">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
            <rect x="9" y="9" width="13" height="13" rx="2" ry="2" />
            <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" />
          </svg>
        </button>
        {expanded && (
          <button className="action-btn danger" onClick={onDelete} title="Delete">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round">
              <polyline points="3 6 5 6 21 6" />
              <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" />
            </svg>
          </button>
        )}
      </div>
    </div>
  );
}
