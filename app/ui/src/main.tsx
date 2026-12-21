import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import "./index.css";

const params = new URLSearchParams(window.location.search);
const initialTheme = params.get("theme") || "light";
document.documentElement.dataset.theme = initialTheme === "dark" ? "dark" : "light";
document.documentElement.classList.toggle("dark", initialTheme === "dark");

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
