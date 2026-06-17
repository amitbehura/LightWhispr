export interface HistoryEntry {
  id: string;
  text: string;
  timestamp: string;
  duration_secs: number;
  model: string;
  language: string;
}

export interface AppSettings {
  model: string;
  language: string;
  cleanup_enabled: boolean;
  auto_paste: boolean;
  hotkey: string;
  sound_enabled: boolean;
  recording_mode: string;
  auto_start: boolean;
}

export interface DownloadProgress {
  model: string;
  percent: number;
  bytes_downloaded: number;
  total_bytes: number;
}
