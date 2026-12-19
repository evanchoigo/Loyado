import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { TrayPopover } from "./components/TrayPopover";
import "./styles/app.css";

const params = new URLSearchParams(window.location.search);
const isTrayView = params.get("view") === "tray";
if (isTrayView) {
  document.documentElement.dataset.view = "tray";
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {isTrayView ? <TrayPopover /> : <App />}
  </React.StrictMode>
);
