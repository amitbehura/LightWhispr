import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import "./styles/layout.css";

import { Layout } from "./components/Layout";
import { Onboarding } from "./components/Onboarding";
import { HistoryPanel } from "./components/history/HistoryPanel";
import { SettingsPanel } from "./components/settings/SettingsPanel";

function App() {
  const [modelReady, setModelReady] = useState<boolean | null>(null);
  const [activePanel, setActivePanel] = useState<"history" | "settings">(
    "history"
  );

  useEffect(() => {
    invoke<boolean>("is_model_downloaded", { model: "base" }).then(
      setModelReady
    );
  }, []);

  if (modelReady === null) {
    return <div className="app-loading" />;
  }

  if (!modelReady) {
    return <Onboarding onComplete={() => setModelReady(true)} />;
  }

  return (
    <Layout activePanel={activePanel} onNavigate={setActivePanel}>
      {activePanel === "history" ? <HistoryPanel /> : <SettingsPanel />}
    </Layout>
  );
}

export default App;
