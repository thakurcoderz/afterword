import "../css/app.css";

import { StrictMode, useEffect, useState } from "react";
import { createRoot } from "react-dom/client";

import Meetings from "@/pages/meetings";
import Settings from "@/pages/settings";

export type View = "meetings" | "settings";

function App() {
  const [view, setView] = useState<View>("meetings");
  useSystemAppearance();

  return view === "settings" ? <Settings onClose={() => setView("meetings")} /> : <Meetings onSettings={() => setView("settings")} />;
}

/** shadcn themes through a `.dark` class; mirror the macOS appearance onto it. */
function useSystemAppearance() {
  useEffect(() => {
    const query = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => document.documentElement.classList.toggle("dark", query.matches);
    apply();
    query.addEventListener("change", apply);
    return () => query.removeEventListener("change", apply);
  }, []);
}

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
