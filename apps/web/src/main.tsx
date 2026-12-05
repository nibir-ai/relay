import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./styles.css";
import "./workbench.css";
import "@fontsource-variable/jetbrains-mono";

import init from "./wasm/workspace";
import binary from "./wasm/workspace_bg.wasm?url&no-inline";

async function start() {
  await init({module_or_path: binary});
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}
void start().catch(() => {
  const root = document.getElementById("root");
  if (root) root.textContent = "Relay could not load the workspace. Reload the page to try again.";
});
