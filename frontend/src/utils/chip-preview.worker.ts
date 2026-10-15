import { PreviewEngine } from "./chip-preview-engine";

const engine = new PreviewEngine();
globalThis.addEventListener("message", (event: MessageEvent<unknown>) => {
  globalThis.postMessage(engine.evaluate(event.data));
});
