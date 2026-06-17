import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { DownloadProgress } from "../types";

interface OnboardingProps {
  onComplete: () => void;
}

export function Onboarding({ onComplete }: OnboardingProps) {
  const [downloading, setDownloading] = useState(false);
  const [percent, setPercent] = useState(0);
  const [error, setError] = useState("");

  async function startDownload() {
    setDownloading(true);
    setError("");

    const unlisten = await listen<DownloadProgress>(
      "model-download-progress",
      (event) => setPercent(event.payload.percent)
    );

    try {
      await invoke("download_model", { model: "base" });
      onComplete();
    } catch (e) {
      setError(String(e));
      setDownloading(false);
    } finally {
      unlisten();
    }
  }

  return (
    <div className="onboarding">
      <div className="onboarding-content">
        <h1 className="onboarding-title">LightWhispr</h1>
        <p className="onboarding-tagline">
          Local speech-to-text. Press F9 anywhere.
        </p>

        <div className="onboarding-card">
          <div className="onboarding-card-header">
            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
              <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4" />
              <polyline points="7 10 12 15 17 10" />
              <line x1="12" y1="15" x2="12" y2="3" />
            </svg>
            <span>Download speech model</span>
          </div>
          <p className="onboarding-card-desc">
            Base model — good balance of speed and accuracy (~142 MB)
          </p>

          {!downloading ? (
            <button className="onboarding-btn" onClick={startDownload}>
              Download & Get Started
            </button>
          ) : (
            <div className="onboarding-progress">
              <div className="progress-bar">
                <div
                  className="progress-fill"
                  style={{ width: `${percent}%` }}
                />
              </div>
              <span className="progress-text">{percent.toFixed(0)}%</span>
            </div>
          )}

          {error && <p className="onboarding-error">{error}</p>}
        </div>
      </div>
    </div>
  );
}
