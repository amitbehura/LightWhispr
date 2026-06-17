import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { HistoryEntry } from "../types";

export function useHistory() {
  const [entries, setEntries] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    invoke<HistoryEntry[]>("get_history")
      .then(setEntries)
      .finally(() => setLoading(false));

    const unlisten = listen<HistoryEntry>("history-updated", (event) => {
      setEntries((prev) => {
        if (prev.some((e) => e.id === event.payload.id)) return prev;
        return [event.payload, ...prev];
      });
    });

    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  async function deleteEntry(id: string) {
    await invoke("delete_history_entry", { id });
    setEntries((prev) => prev.filter((e) => e.id !== id));
  }

  async function clearHistory() {
    await invoke("clear_history");
    setEntries([]);
  }

  async function copyEntry(id: string) {
    await invoke("copy_history_entry", { id });
  }

  return { entries, loading, deleteEntry, clearHistory, copyEntry };
}
