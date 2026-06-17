import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { AppSettings } from "../types";

export function useSettings() {
  const [settings, setSettings] = useState<AppSettings | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    invoke<AppSettings>("get_settings")
      .then(setSettings)
      .finally(() => setLoading(false));
  }, []);

  async function updateSettings(partial: Partial<AppSettings>) {
    if (!settings) return;
    const updated = { ...settings, ...partial };
    await invoke("update_settings", { settings: updated });
    setSettings(updated);
  }

  return { settings, loading, updateSettings };
}
