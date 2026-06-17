import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { DownloadProgress } from "../../types";

const MODELS = [
  { name: "tiny", label: "Tiny", size: "~75 MB", desc: "Fastest, lower accuracy" },
  { name: "base", label: "Base", size: "~142 MB", desc: "Good balance" },
  { name: "small", label: "Small", size: "~466 MB", desc: "Better accuracy" },
  { name: "medium", label: "Medium", size: "~1.5 GB", desc: "Best accuracy, slower" },
];

interface Props {
  currentModel: string;
  onSelect: (model: string) => void;
}

export function ModelSection({ currentModel, onSelect }: Props) {
  const [downloaded, setDownloaded] = useState<Record<string, boolean>>({});
  const [downloading, setDownloading] = useState<string | null>(null);
  const [percent, setPercent] = useState(0);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const checkAll = async () => {
      const results = await Promise.all(
        MODELS.map((m) =>
          invoke<boolean>("is_model_downloaded", { model: m.name })
            .then((ok) => [m.name, ok] as const)
            .catch(() => [m.name, false] as const)
        )
      );
      setDownloaded(Object.fromEntries(results));
    };
    checkAll();
  }, []);

  async function downloadModel(name: string) {
    setDownloading(name);
    setPercent(0);
    setError(null);

    const unlisten = await listen<DownloadProgress>(
      "model-download-progress",
      (e) => setPercent(e.payload.percent)
    );

    try {
      await invoke("download_model", { model: name });
      setDownloaded((prev) => ({ ...prev, [name]: true }));
    } catch (e) {
      setError(`Failed to download ${name}: ${String(e)}`);
    } finally {
      unlisten();
      setDownloading(null);
    }
  }

  return (
    <div className="settings-section">
      <h3 className="settings-section-title">Model</h3>
      {error && <p className="onboarding-error" style={{ marginBottom: 8 }}>{error}</p>}
      <div className="model-list">
        {MODELS.map((m) => {
          const isDownloaded = downloaded[m.name];
          const isActive = currentModel === m.name;
          const isDownloading = downloading === m.name;

          return (
            <div
              key={m.name}
              className={`model-item ${isActive ? "active" : ""}`}
              onClick={() => isDownloaded && onSelect(m.name)}
            >
              <div className="model-item-left">
                <div className={`model-radio ${isActive ? "checked" : ""}`}>
                  {isActive && <div className="model-radio-dot" />}
                </div>
                <div className="model-item-info">
                  <span className="model-name">{m.label}</span>
                  <span className="model-desc">{m.desc}</span>
                </div>
              </div>
              <div className="model-item-right">
                {isDownloading ? (
                  <span className="model-progress">{percent.toFixed(0)}%</span>
                ) : isDownloaded ? (
                  <span className="model-size">{m.size}</span>
                ) : (
                  <button
                    className="model-download-btn"
                    onClick={(e) => {
                      e.stopPropagation();
                      downloadModel(m.name);
                    }}
                  >
                    Download {m.size}
                  </button>
                )}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
