import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useSettings } from "../../hooks/useSettings";
import { HotkeyRecorder } from "./HotkeyRecorder";
import { ModelSection } from "./ModelSection";

const LANGUAGES = [
  { code: "en", label: "English" },
  { code: "es", label: "Spanish" },
  { code: "fr", label: "French" },
  { code: "de", label: "German" },
  { code: "it", label: "Italian" },
  { code: "pt", label: "Portuguese" },
  { code: "ja", label: "Japanese" },
  { code: "zh", label: "Chinese" },
  { code: "ko", label: "Korean" },
  { code: "ru", label: "Russian" },
  { code: "hi", label: "Hindi" },
  { code: "ar", label: "Arabic" },
];

export function SettingsPanel() {
  const { settings, loading, updateSettings } = useSettings();
  const [autoStart, setAutoStart] = useState(false);

  useEffect(() => {
    invoke<boolean>("get_autostart")
      .then(setAutoStart)
      .catch(() => {});
  }, []);

  if (loading || !settings) {
    return <div className="panel-loading">Loading...</div>;
  }

  const handleAutoStartChange = async (enabled: boolean) => {
    try {
      await invoke("set_autostart", { enabled });
      setAutoStart(enabled);
    } catch (e) {
      console.error("Failed to set autostart:", e);
    }
  };

  return (
    <div className="settings-panel">
      <h2 className="settings-title">Settings</h2>

      <ModelSection
        currentModel={settings.model}
        onSelect={(model) => updateSettings({ model })}
      />

      <div className="settings-section">
        <h3 className="settings-section-title">Language</h3>
        <select
          className="settings-select"
          value={settings.language}
          onChange={(e) => updateSettings({ language: e.target.value })}
        >
          {LANGUAGES.map((lang) => (
            <option key={lang.code} value={lang.code}>
              {lang.label}
            </option>
          ))}
        </select>
      </div>

      <div className="settings-section">
        <h3 className="settings-section-title">Recording Mode</h3>
        <div className="recording-mode-group">
          <label
            className={`recording-mode-option ${settings.recording_mode === "toggle" ? "active" : ""}`}
          >
            <input
              type="radio"
              name="recording_mode"
              value="toggle"
              checked={settings.recording_mode === "toggle"}
              onChange={() => updateSettings({ recording_mode: "toggle" })}
            />
            <div className="recording-mode-info">
              <span className="recording-mode-label">Toggle</span>
              <span className="recording-mode-desc">
                Press hotkey to start, press again to stop
              </span>
            </div>
          </label>
          <label
            className={`recording-mode-option ${settings.recording_mode === "push_to_talk" ? "active" : ""}`}
          >
            <input
              type="radio"
              name="recording_mode"
              value="push_to_talk"
              checked={settings.recording_mode === "push_to_talk"}
              onChange={() =>
                updateSettings({ recording_mode: "push_to_talk" })
              }
            />
            <div className="recording-mode-info">
              <span className="recording-mode-label">Push-to-talk</span>
              <span className="recording-mode-desc">
                Hold hotkey to record, release to stop
              </span>
            </div>
          </label>
        </div>
      </div>

      <div className="settings-section">
        <h3 className="settings-section-title">Transcription</h3>

        <label className="settings-toggle">
          <div className="toggle-info">
            <span className="toggle-label">Remove filler words</span>
            <span className="toggle-desc">
              Removes um, uh, like, and other filler words
            </span>
          </div>
          <div className="toggle-switch">
            <input
              type="checkbox"
              checked={settings.cleanup_enabled}
              onChange={(e) =>
                updateSettings({ cleanup_enabled: e.target.checked })
              }
            />
            <span className="toggle-slider" />
          </div>
        </label>

        <label className="settings-toggle">
          <div className="toggle-info">
            <span className="toggle-label">Auto-paste after dictation</span>
            <span className="toggle-desc">
              Pastes text into the active window. When off, copies to clipboard
              only.
            </span>
          </div>
          <div className="toggle-switch">
            <input
              type="checkbox"
              checked={settings.auto_paste}
              onChange={(e) =>
                updateSettings({ auto_paste: e.target.checked })
              }
            />
            <span className="toggle-slider" />
          </div>
        </label>

        <label className="settings-toggle">
          <div className="toggle-info">
            <span className="toggle-label">Sound feedback</span>
            <span className="toggle-desc">
              Play a subtle sound when recording starts and stops
            </span>
          </div>
          <div className="toggle-switch">
            <input
              type="checkbox"
              checked={settings.sound_enabled}
              onChange={(e) =>
                updateSettings({ sound_enabled: e.target.checked })
              }
            />
            <span className="toggle-slider" />
          </div>
        </label>
      </div>

      <div className="settings-section">
        <h3 className="settings-section-title">Hotkey</h3>
        <HotkeyRecorder
          currentHotkey={settings.hotkey}
          onChanged={(hotkey) => updateSettings({ hotkey })}
        />
      </div>

      <div className="settings-section">
        <h3 className="settings-section-title">System</h3>
        <label className="settings-toggle">
          <div className="toggle-info">
            <span className="toggle-label">Launch on startup</span>
            <span className="toggle-desc">
              Start LightWhispr when you log in
            </span>
          </div>
          <div className="toggle-switch">
            <input
              type="checkbox"
              checked={autoStart}
              onChange={(e) => handleAutoStartChange(e.target.checked)}
            />
            <span className="toggle-slider" />
          </div>
        </label>
      </div>
    </div>
  );
}
