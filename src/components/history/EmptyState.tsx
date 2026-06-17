interface Props {
  hasEntries: boolean;
}

export function EmptyState({ hasEntries }: Props) {
  return (
    <div className="empty-state">
      <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" className="empty-icon">
        <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z" />
        <path d="M19 10v2a7 7 0 0 1-14 0v-2" />
        <line x1="12" y1="19" x2="12" y2="23" />
        <line x1="8" y1="23" x2="16" y2="23" />
      </svg>
      <p className="empty-title">
        {hasEntries ? "No matching results" : "No transcriptions yet"}
      </p>
      <p className="empty-subtitle">
        {hasEntries
          ? "Try a different search term"
          : "Press F9 to start dictating"}
      </p>
    </div>
  );
}
