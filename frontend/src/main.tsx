import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { configuration } from "./config";

const container = document.getElementById("root");
if (container === null) {
  throw new TypeError("The foundation HTML entry must contain a root element");
}

createRoot(container).render(
  <StrictMode>
    <main data-protocol-version={configuration.protocolVersion}>OpenHoldem foundation</main>
  </StrictMode>,
);
