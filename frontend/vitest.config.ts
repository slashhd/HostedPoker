import { defineConfig } from "vitest/config";
import type { Reporter } from "vitest/node";

export default defineConfig({
  test: {
    include: ["src/**/*.test.{ts,tsx}"],
    environment: "node",
    passWithNoTests: false,
    reporters: [
      "default",
      {
        onTestRunEnd(modules) {
          const executed = modules.some(
            (module) =>
              !module.children.allTests("passed").next().done ||
              !module.children.allTests("failed").next().done,
          );
          if (!executed) {
            process.stderr.write("No tests executed; refusing a zero-test success.\n");
            process.exitCode = 1;
          }
        },
      } satisfies Reporter,
    ],
  },
});
