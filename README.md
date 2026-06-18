<div align="center">

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="80" height="80">
  <rect width="512" height="512" rx="100" fill="#0c0c10"/>
  <path d="M256 460 L160 200 Q256 20 400 60 Q320 80 280 160 Z" fill="#4f6ef7"/>
  <path d="M256 460 L352 200 Q256 20 400 60 Q360 100 300 180 Z" fill="#4f6ef7" opacity="0.55"/>
  <rect x="240" y="390" width="32" height="80" rx="4" fill="white" transform="rotate(-2 256 430)"/>
  <path d="M248 390 L256 460 L264 390" fill="white"/>
</svg>

# LightWhispr

**Local speech-to-text for Windows. Press a key, speak, done.**

[![Release](https://img.shields.io/github/v/release/amitbehura/LightWhispr?color=4f6ef7&label=version)](https://github.com/amitbehura/LightWhispr/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-blue?color=4f6ef7)](https://github.com/amitbehura/LightWhispr/releases/latest)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

[**Download**](https://github.com/amitbehura/LightWhispr/releases/download/v0.1.0/LightWhispr_0.1.0_x64-setup.exe) · [**Landing Page**](https://amitbehura.github.io/LightWhispr/)

</div>

---

## What is LightWhispr?

LightWhispr is a lightweight Windows desktop app that transcribes your speech and pastes the text anywhere your cursor is — in any app, any field, any window.

It runs **entirely offline**. Your voice never leaves your machine. No cloud, no accounts, no subscriptions.

Press **F9**, speak, press **F9** again. That's it.

---

## Features

| Feature | Detail |
|---|---|
| **100% offline** | Powered by [whisper.cpp](https://github.com/ggerganov/whisper.cpp) running locally |
| **Global hotkey** | Works in any app — browser, Word, Slack, email |
| **Two recording modes** | Push-to-hold or press-once-to-toggle |
| **Auto-paste** | Text is typed directly at your cursor via the clipboard |
| **Smart cleanup** | Removes filler words (*um*, *uh*, *like*) automatically |
| **Transcription history** | Review and copy past recordings from the app |
| **Sound feedback** | Audio chirps signal recording start and stop |
| **Auto-start** | Optionally launch at Windows boot |
| **Customizable hotkey** | Change F9 to any key combination |
| **Multiple Whisper models** | Choose speed vs. accuracy tradeoff |
| **Lightweight** | 3.3 MB installer — model downloads separately on first run |

---

## Installation

### Download

**[LightWhispr_0.1.0_x64-setup.exe](https://github.com/amitbehura/LightWhispr/releases/download/v0.1.0/LightWhispr_0.1.0_x64-setup.exe)** — 3.3 MB · Windows 10/11 x64

Run the installer and follow the prompts. LightWhispr will appear in your system tray.

### Windows SmartScreen Warning

Because LightWhispr is not yet code-signed, Windows may show a security prompt when you run the installer. This is expected for open-source apps without a paid certificate.

**To proceed:**

1. If you see **"Windows protected your PC"** (blue SmartScreen dialog):
   - Click **More info**
   - Click **Run anyway**

2. If you see **"Unknown publisher"** in the UAC prompt:
   - Click **Yes** to continue

The app is open source — you can review every line of code in this repository.

### First Run

On first launch, LightWhispr downloads the Whisper speech model (~142 MB). This happens once in the background and is shown in the Settings panel. After that, everything is fully offline.

---

## Usage

### Basic

1. **Open LightWhispr** — the feather icon appears in your system tray
2. **Click the tray icon** to open the app window and download the model (first time only)
3. **Place your cursor** in any text field — email, document, browser, anything
4. **Press F9** — you'll hear a chirp and recording starts
5. **Speak naturally** — say what you want to type
6. **Press F9 again** — transcription runs and text is pasted at your cursor

### Recording Modes

| Mode | How it works |
|---|---|
| **Toggle** *(default)* | Press once to start, press again to stop |
| **Push-to-talk** | Hold the hotkey while speaking, release to transcribe |

Switch between modes in **Settings → Recording Mode**.

### Settings Panel

Open the app from the tray icon to access:

- **Hotkey** — click the field and press any key combination to rebind
- **Recording mode** — toggle or push-to-talk
- **Whisper model** — choose between models (larger = more accurate, slower)
- **Language** — set your spoken language for better accuracy
- **Sound feedback** — toggle the chirp tones on/off
- **Auto-start** — launch LightWhispr when Windows starts

---

## Building from Source

### Prerequisites

| Tool | Version | Notes |
|---|---|---|
| [Rust](https://rustup.rs/) | stable | Install via rustup |
| [Node.js](https://nodejs.org/) | 18+ | LTS recommended |
| [LLVM](https://releases.llvm.org/) | **18 exactly** | Install to `C:\LLVM18` — see note below |
| [CMake](https://cmake.org/download/) | 3.20+ | Required by whisper.cpp |

> **LLVM version matters.** whisper-rs-sys uses `bindgen` which requires LLVM/Clang. LLVM versions newer than 18 break the build. Install LLVM 18 and set the environment variable before building:
>
> ```powershell
> $env:LIBCLANG_PATH = "C:\LLVM18\bin"
> ```

### Build

```powershell
# Clone the repo
git clone https://github.com/amitbehura/LightWhispr.git
cd LightWhispr

# Install Node dependencies
npm install

# Set LLVM path (required for whisper-rs-sys)
$env:LIBCLANG_PATH = "C:\LLVM18\bin"

# Development mode (hot-reload UI, live Rust backend)
npm run tauri dev

# Production build (generates NSIS installer in src-tauri/target/release/bundle/)
npm run tauri build
```

The first build takes several minutes — Rust compiles whisper.cpp from source. Subsequent builds are fast.

### Icon

The app icon is generated from an SVG source:

```powershell
# Convert SVG to all required icon sizes
node scripts/generate-icon.mjs
npx tauri icon src-tauri/icons/app-icon.png
```

---

## Tech Stack

| Layer | Technology |
|---|---|
| **Framework** | [Tauri v2](https://tauri.app/) — Rust backend, WebView frontend |
| **Frontend** | React + TypeScript (Vite) |
| **Speech recognition** | [whisper-rs](https://github.com/tazz4843/whisper-rs) / [whisper.cpp](https://github.com/ggerganov/whisper.cpp) |
| **Audio capture** | [cpal](https://github.com/RustAudio/cpal) |
| **Text injection** | [enigo](https://github.com/enigo-rs/enigo) + [arboard](https://github.com/1Password/arboard) |
| **Global hotkey** | tauri-plugin-global-shortcut |
| **Auto-start** | tauri-plugin-autostart |
| **Sound playback** | Windows `PlaySoundW` API |

---

## Project Structure

```
LightWhispr/
├── src/                    # React frontend
│   ├── components/         # UI components (Settings, History, HotkeyRecorder)
│   └── styles/             # CSS
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Tauri app entry point
│   │   ├── audio.rs        # Microphone capture + resampling
│   │   ├── whisper.rs      # Whisper model loading + transcription
│   │   ├── hotkey.rs       # Global shortcut management
│   │   ├── paste.rs        # Clipboard + keyboard injection
│   │   ├── sound.rs        # WAV chirp tone generation + playback
│   │   └── cleanup.rs      # Filler word removal
│   └── icons/              # App icons (all sizes)
└── docs/                   # GitHub Pages landing page
```

---

## Privacy

- **No network calls** — all processing happens on your machine
- **No telemetry** — nothing is sent anywhere
- **No account required** — install and use immediately
- **Audio is never saved** — recordings are transcribed in memory and discarded
- **Model downloads once** — from [Hugging Face](https://huggingface.co/) on first run, then cached locally

---

## License

[MIT](LICENSE) — Copyright © 2026 Amit Behura

---

<div align="center">
Built with Rust, React, and whisper.cpp · Windows 10/11 · v0.1.0
</div>
