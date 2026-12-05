import { mkdirSync, mkdtempSync } from "node:fs";
import { createServer } from "node:net";
import { resolve } from "node:path";
import { defineConfig } from "@playwright/test";

const databaseRoot = resolve(import.meta.dirname, "test-results/access-db");
mkdirSync(databaseRoot, { recursive: true });
const databaseKey = "OPENHOLDEM_ACCESS_TEST_DB_DIRECTORY";
process.env[databaseKey] ??= mkdtempSync(resolve(databaseRoot, "run-"));
const databaseDirectory = process.env[databaseKey];
const specNames = [
  "access",
  "poker",
  "table-settings",
  "played-hand",
  "three-player-order",
  "chip-betting",
  "private-round",
] as const;
const reservations = [];
const suites = [];

for (const name of specNames) {
  const portKey = `OPENHOLDEM_ACCESS_TEST_PORT_${name.toUpperCase().replaceAll("-", "_")}`;
  if (process.env[portKey] === undefined) {
    const reservation = createServer();
    await new Promise<void>((resolve, reject) => {
      reservation.once("error", reject);
      reservation.listen(0, "127.0.0.1", resolve);
    });
    const address = reservation.address();
    if (address === null || typeof address === "string") {
      throw new TypeError("Expected a TCP address for the access test server");
    }
    process.env[portKey] = String(address.port);
    reservations.push(reservation);
  }
  const port = process.env[portKey];
  suites.push({ name, port, baseURL: `http://127.0.0.1:${port}` });
}

// Hold all reservations until every suite has a distinct port.
await Promise.all(
  reservations.map(
    (reservation) =>
      new Promise<void>((resolve, reject) => {
        reservation.close((error) => (error ? reject(error) : resolve()));
      }),
  ),
);

export default defineConfig({
  testDir: "../e2e",
  tsconfig: "../e2e/tsconfig.json",
  projects: suites.map(({ name, baseURL }) => ({
    name,
    testMatch: `**/${name}.spec.ts`,
    use: { baseURL },
  })),
  outputDir: "test-results/access",
  forbidOnly: true,
  reporter: "list",
  use: { browserName: "chromium" },
  webServer: suites.map(({ name, port, baseURL }) => ({
    command: "cargo run --locked --manifest-path backend/Cargo.toml -- --local",
    cwd: "..",
    env: {
      OPENHOLDEM_PORT: port,
      OPENHOLDEM_DB_PATH: resolve(databaseDirectory, `${name}.sqlite`),
    },
    url: baseURL,
    reuseExistingServer: false,
    timeout: 120_000,
  })),
});
