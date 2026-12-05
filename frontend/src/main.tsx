import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { Access } from "./access";
import "./access.css";

const container = document.getElementById("root");
if (container === null) {
  throw new TypeError("The foundation HTML entry must contain a root element");
}

createRoot(container).render(
  <StrictMode>
    <Access />
  </StrictMode>,
);
