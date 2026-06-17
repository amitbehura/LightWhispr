import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { AppSettings } from "../types";

type Status = "ready" | "recording" | "transcribing";

export function StatusBar() {
  const [status, setStatus] = useState<Status>("ready");
  const [model, setModel] = useState("base");
  const [hotkey, setHotkey] = useState("F9");

  useEffect(() => {
    invoke<AppSettings>("get_settings").then((s) => {
      setModel(s.model);
      setHotkey(s.hotkey);
    });

    const unlisteners: Array<() => void> = [];

    const setup = async () => {
      unlisteners.push(
        await listen("recording-started", () => setStatus("recording")),
        await listen("recording-stopped", () => setStatus("transcribing")),
        await listen("history-updated", () => setStatus("ready"))
      );
    };
    setup();

    return () => {
      unlisteners.forEach((f) => f());
    };
  }, []);

  return (
    <footer className="statusbar">
      <div className="statusbar-left">
        <span className={`status-dot ${status}`} />
        <span className="status-text">
          {status === "recording"
            ? "Recording..."
            : status === "transcribing"
              ? "Transcribing..."
              : "Ready"}
        </span>
      </div>
      <div className="statusbar-right">
        <span className="status-badge">{model}</span>
        <span className="status-hotkey">
          <kbd>{hotkey}</kbd> to dictate
        </span>
      </div>
    </footer>
  );
}
