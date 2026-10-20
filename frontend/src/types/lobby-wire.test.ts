import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { expect, it } from "vitest";
import { z } from "zod";
import { LobbyAssembler } from "./lobby";
import { ProtocolValidationError, parseRestResponse } from "./protocol";

it("reconstructs exact Rust 128-room queue frames without intermediate publication", () => {
  const output = execFileSync(
    "cargo",
    [
      "test",
      "--locked",
      "--manifest-path",
      "backend/Cargo.toml",
      "--test",
      "lobby_wire",
      "rust_queue_exports_complete_large_revisions",
      "--",
      "--exact",
      "--nocapture",
    ],
    {
      cwd: fileURLToPath(new URL("../../../", import.meta.url)),
      env: { ...process.env, RUSTFLAGS: "-D warnings" },
      encoding: "utf8",
      timeout: 120000,
      maxBuffer: 8 * 1024 * 1024,
    },
  );
  expect(output).toContain("test result: ok. 1 passed;");
  const records = output.split(/\r?\n/).filter((line) => line.startsWith("TASK19A_WIRE="));
  expect(records).toHaveLength(1);
  const record = records[0];
  if (!record) throw new TypeError("Missing Rust wire output");
  const cases = z
    .array(
      z
        .object({
          expected: z.unknown(),
          frames: z.array(z.string()).min(2).max(32),
          preserved: z.literal(31),
        })
        .strict(),
    )
    .length(6)
    .parse(JSON.parse(record.slice("TASK19A_WIRE=".length)));

  for (const sample of cases) {
    const expected = parseRestResponse(sample.expected);
    if (expected.type !== "rooms") throw new TypeError("Missing complete Rust lobby");
    const assembler = new LobbyAssembler();
    for (const [index, frame] of sample.frames.entries()) {
      expect(Buffer.byteLength(frame, "utf8")).toBeLessThanOrEqual(65536);
      const complete = assembler.accept(JSON.parse(frame));
      if (index < sample.frames.length - 1) {
        expect(complete).toBeUndefined();
        expect(assembler.snapshot).toBeUndefined();
      } else {
        expect(complete).toEqual(expected.snapshot);
      }
    }
    expect(assembler.snapshot?.rooms).toHaveLength(128);
    const firstFrame = sample.frames[0];
    if (!firstFrame) throw new TypeError("Missing first frame");
    expect(assembler.accept(JSON.parse(firstFrame))).toBeUndefined();
    expect(() => assembler.accept({ type: "lobby_updated", protocolVersion: 1, part: {} })).toThrow(
      ProtocolValidationError,
    );
    expect(assembler.snapshot).toEqual(expected.snapshot);
    assembler.reset();
    for (const frame of [...sample.frames].reverse()) assembler.accept(JSON.parse(frame));
    expect(assembler.snapshot).toEqual(expected.snapshot);
  }
}, 120000);
