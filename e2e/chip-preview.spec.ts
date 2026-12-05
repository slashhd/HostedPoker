import { expect, test } from "@playwright/test";

test("real Worker previews round-trip, cap memory, coalesce cancellation and terminate", async ({
  page,
}) => {
  const errors: string[] = [];
  let workers = 0;
  page.on("worker", () => {
    workers++;
  });
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto("/");
  const result = await page.evaluate(async (path) => {
    const module: unknown = await import(path);
    if (
      typeof module !== "object" ||
      module === null ||
      !("runPreviewQA" in module) ||
      typeof module.runPreviewQA !== "function"
    )
      throw new TypeError("Missing browser QA module");
    const result: unknown = await module.runPreviewQA();
    return result;
  }, "/src/utils/chip-preview.browser.ts");
  expect(result).toMatchObject({
    shared: true,
    snapshot: { counts: [0, 2, 0], value: "6" },
    first: { counts: [0, 2, 0], value: "6" },
    maximum: [0, 0, 250000],
    repeated: { builds: 1, entries: 1, bytes: 4000004 },
    physical: { counts: [2, 0, 2], value: "10" },
    numeric: { counts: null, value: "10" },
    overCap: "CirculatingLimit",
    bounded: { inFlight: 1, queued: 1, closed: false },
    cancelledCode: "Superseded",
    published: 0,
    cache: { entries: 8, bytes: 32000032 },
    terminated: "Closed",
    afterClose: "Closed",
    status: { inFlight: 0, queued: 0, closed: true },
    outcomes: [
      ...Array.from({ length: 99 }, () => ({ type: "rejected", code: "Superseded" })),
      { type: "resolved", counts: [0, 2, 0, 1], value: "11" },
    ],
  });
  expect(workers).toBe(1);
  expect(errors).toEqual([]);
});

test("real Worker rejects unknown and over-cap messages before cache allocation", async ({
  page,
}) => {
  await page.goto("/");
  const result = await page.evaluate(async (path) => {
    const module: unknown = await import(path);
    if (
      typeof module !== "object" ||
      module === null ||
      !("runRawWorkerQA" in module) ||
      typeof module.runRawWorkerQA !== "function"
    )
      throw new TypeError("Missing raw-worker QA module");
    const result: unknown = await module.runRawWorkerQA();
    return result;
  }, "/src/utils/chip-preview.browser.ts");
  expect(result).toEqual({
    cap: { type: "error", id: 1, code: "CirculatingLimit" },
    malformed: { type: "error", id: 2, code: "InvalidMessage" },
    unknown: { type: "error", id: 3, code: "InvalidMessage" },
    valid: {
      type: "preview",
      id: 4,
      counts: [0, 2, 0],
      value: "6",
      stats: { entries: 1, builds: 1, bytes: 4000004 },
    },
  });
});
