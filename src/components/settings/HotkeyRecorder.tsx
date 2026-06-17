import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

interface Props {
  currentHotkey: string;
  onChanged: (hotkey: string) => void;
}

const KEY_MAP: Record<string, string> = {
  " ": "Space",
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
};

function eventToHotkeyString(e: React.KeyboardEvent): string {
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Super");

  const key = e.key;
  if (["Control", "Alt", "Shift", "Meta"].includes(key)) return "";

  const mapped = KEY_MAP[key] || key;
  parts.push(mapped.length === 1 ? mapped.toUpperCase() : mapped);

  return parts.join("+");
}

export function HotkeyRecorder({ currentHotkey, onChanged }: Props) {
  const [listening, setListening] = useState(false);
  const [error, setError] = useState("");

  const handleKeyDown = async (e: React.KeyboardEvent) => {
    e.preventDefault();
    e.stopPropagation();

    if (e.key === "Escape") {
      setListening(false);
      return;
    }

    const combo = eventToHotkeyString(e);
    if (!combo) return;

    try {
      await invoke("update_hotkey", { hotkey: combo });
      onChanged(combo);
      setListening(false);
      setError("");
    } catch (err) {
      setError(String(err));
    }
  };

  if (listening) {
    return (
      <div className="hotkey-recorder">
        <div
          className="hotkey-capture"
          tabIndex={0}
          autoFocus
          onKeyDown={handleKeyDown}
          onBlur={() => setListening(false)}
        >
          Press a key...
        </div>
        <span className="toggle-desc">Escape to cancel</span>
        {error && <div className="hotkey-error">{error}</div>}
      </div>
    );
  }

  return (
    <div className="hotkey-recorder">
      <kbd>{currentHotkey}</kbd>
      <button
        className="hotkey-change-btn"
        onClick={() => {
          setListening(true);
          setError("");
        }}
      >
        Change
      </button>
    </div>
  );
}
