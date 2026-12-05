import { createServer } from "node:net";
import { defineConfig } from "@playwright/test";

if (process.env["OPENHOLDEM_E2E_PORT"] === undefined) {
  const portReservation = createServer();
  await new Promise<void>((resolve, reject) => {
    portReservation.once("error", reject);
    portReservation.listen(0, "127.0.0.1", resolve);
  });
  const address = portReservation.address();
  if (address === null || typeof address === "string") {
    throw new TypeError("Expected a TCP address for the browser test server");
  }
  process.env["OPENHOLDEM_E2E_PORT"] = String(address.port);
  await new Promise<void>((resolve, reject) => {
    portReservation.close((error) => (error ? reject(error) : resolve()));
  });
}
const port = Number(process.env["OPENHOLDEM_E2E_PORT"]);
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: "../e2e",
  tsconfig: "../e2e/tsconfig.json",
  testMatch: "**/*.spec.ts",
  testIgnore: [
    "**/access.spec.ts",
    "**/poker.spec.ts",
    "**/table-settings.spec.ts",
    "**/played-hand.spec.ts",
    "**/three-player-order.spec.ts",
    "**/chip-betting.spec.ts",
    "**/private-round.spec.ts",
  ],
  fullyParallel: true,
  forbidOnly: true,
  retries: 0,
  reporter: "list",
  use: { baseURL, browserName: "chromium", trace: "retain-on-failure" },
  webServer: {
    command: `npm run dev -- --host 127.0.0.1 --port ${port} --strictPort`,
    url: baseURL,
    reuseExistingServer: false,
    timeout: 30_000,
  },
});
