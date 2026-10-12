import { describe, expect, it } from "vitest";
import { configurationSchema } from "./config";

describe("foundation configuration", () => {
  it("defaults are valid when configuration is omitted", () => {
    const input = {};

    const configuration = configurationSchema.parse(input);

    expect(configuration).toEqual({ apiBasePath: "/api/v1", protocolVersion: 1 });
  });

  it.each([
    { protocolVersion: 2 },
    { protocolVersion: "1" },
    { apiBasePath: "https://example.invalid/api/v1" },
    { unexpected: true },
    null,
  ])("invalid configuration is rejected: %j", (input) => {
    const result = configurationSchema.safeParse(input);

    expect(result.success).toBe(false);
  });
});
