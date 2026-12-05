import { describe, expect, it } from "vitest";
import { PreviewEngine } from "./chip-preview-engine";
import { parsePreviewReply } from "./chip-preview-protocol";
import fixtures from "./fixtures/chips.json";
import { ChipError } from "./money";

const change = {
  type: "change",
  id: 1,
  cap: "100",
  amount: "6",
  solver: { type: "custom", values: ["1", "3", "4"] },
} as const;
describe("preview boundary", () => {
  it.each(fixtures.transfers)(
    "matches Rust owned-chip transfer for $values, debit $debit and selection $selection",
    (fixture) => {
      const engine = new PreviewEngine();
      const request = {
        type: "physical",
        id: 1,
        cap: fixture.cap,
        solver: { type: "custom", values: fixture.values },
        counts: fixture.counts,
        payment:
          fixture.selection === null
            ? { type: "automatic", debit: fixture.debit }
            : { type: "manual", debit: fixture.debit, counts: fixture.selection },
      };
      const original = structuredClone(request);

      const result = engine.evaluate(request);

      expect(result).toMatchObject({
        type: "preview",
        counts: fixture.result.ok.counts,
        value: fixture.result.ok.value,
      });
      expect(request).toEqual(original);
    },
  );
  it("returns untouched holdings plus only necessary change for physical automatic payment", () => {
    const engine = new PreviewEngine();

    const result = engine.evaluate({
      type: "physical",
      id: 3,
      cap: "100",
      solver: change.solver,
      counts: [0, 0, 3],
      payment: { type: "automatic", debit: "6" },
    });

    expect(result).toEqual({
      type: "preview",
      id: 3,
      counts: [2, 0, 1],
      value: "6",
      stats: { entries: 1, builds: 1, bytes: 404 },
    });
  });
  it.each([
    { ...change, cap: "1000001" },
    { ...change, cap: "0" },
    { ...change, amount: "101" },
    { ...change, amount: 6 },
    { ...change, amount: "01" },
    { ...change, authority: true },
    { ...change, solver: { type: "custom", values: ["1", "1"] } },
    {
      ...change,
      solver: { type: "custom", values: ["1", "2", "3", "4", "5", "6", "7", "8", "9"] },
    },
    { ...change, solver: { type: "automatic", target: "100001" } },
    {
      type: "physical",
      id: 1,
      cap: "100",
      solver: change.solver,
      counts: [0, 0, 3],
      payment: { type: "manual", debit: "1", counts: [0, 1, 0] },
    },
    {
      type: "physical",
      id: 1,
      cap: "100",
      solver: change.solver,
      counts: [0, 0, 3],
      payment: { type: "automatic", debit: "13" },
    },
    {
      type: "physical",
      id: 1,
      cap: "100",
      solver: change.solver,
      counts: [4294967295, 0, 0],
      payment: { type: "automatic", debit: "1" },
    },
  ])("rejects invalid input before allocating or changing cache when payload is %j", (payload) => {
    const engine = new PreviewEngine();
    const input = structuredClone(payload);
    const result = engine.evaluate(input);
    expect(result.type).toBe("error");
    expect(engine.stats).toEqual({ entries: 0, builds: 0, bytes: 0 });
    expect(input).toEqual(payload);
  });
  it("keeps numeric previews inventory-free when no physical payload is supplied", () => {
    const engine = new PreviewEngine();
    const result = engine.evaluate({
      type: "numeric",
      id: 2,
      cap: "100",
      stack: "12",
      payment: { type: "automatic", debit: "2" },
    });
    expect(result).toEqual({
      type: "preview",
      id: 2,
      counts: null,
      value: "10",
      stats: { entries: 0, builds: 0, bytes: 0 },
    });
  });
  it.each([
    {
      type: "preview",
      id: 1,
      counts: [0, 2, 0],
      value: 6,
      stats: { entries: 1, builds: 1, bytes: 404 },
    },
    {
      type: "preview",
      id: 1,
      counts: [4294967296],
      value: "6",
      stats: { entries: 1, builds: 1, bytes: 404 },
    },
    {
      type: "preview",
      id: 1,
      counts: [0, 2, 0],
      value: "6",
      stats: { entries: 9, builds: 9, bytes: 404 },
    },
    { type: "error", id: 1, code: "arbitrary" },
  ])(
    "rejects malformed replies before handing results to a consumer when payload is %j",
    (payload) => {
      expect(() => parsePreviewReply(payload)).toThrow(ChipError);
    },
  );
});
