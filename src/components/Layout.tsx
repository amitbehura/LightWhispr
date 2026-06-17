import { Sidebar } from "./Sidebar";
import { StatusBar } from "./StatusBar";

interface LayoutProps {
  activePanel: "history" | "settings";
  onNavigate: (panel: "history" | "settings") => void;
  children: React.ReactNode;
}

export function Layout({ activePanel, onNavigate, children }: LayoutProps) {
  return (
    <div className="layout">
      <Sidebar activePanel={activePanel} onNavigate={onNavigate} />
      <main className="layout-content">{children}</main>
      <StatusBar />
    </div>
  );
}
