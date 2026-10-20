import { describe, expect, it } from "vitest";
import { LobbyAssembler } from "./lobby";
import { event, room } from "./lobby-test-support";
import { ProtocolValidationError } from "./protocol";

describe("lobby revision isolation", () => {
  it.each(["accept", "snapshot"])(
    "isolates internal evidence when %s output is mutated",
    (access) => {
      const assembler = new LobbyAssembler();
      assembler.accept(event(0));
      const completed = assembler.accept(event(1));
      const output = access === "accept" ? completed : assembler.snapshot;
      const first = output?.rooms[0];
      if (!first) throw new TypeError("Missing completed room");

      Reflect.set(first.settings, "name", "consumer mutation");

      expect(assembler.snapshot?.rooms[0]?.settings.name).toBe(room(0).settings.name);
      expect(assembler.accept(event(0))).toBeUndefined();
    },
  );

  it("isolates pending and completed state when the original input objects change", () => {
    const assembler = new LobbyAssembler();
    const input = structuredClone(event(0));
    assembler.accept(input);
    input.part.rooms[0]?.settings && Reflect.set(input.part.rooms[0].settings, "name", "changed");
    const last = structuredClone(event(1));

    const completed = assembler.accept(last);
    Reflect.set(last.part, "rooms", []);

    expect(completed?.rooms).toEqual([room(0), room(1)]);
    expect(assembler.snapshot).toEqual(completed);
  });

  it("detects nested completed-part conflicts but accepts equivalent object key ordering", () => {
    const assembler = new LobbyAssembler();
    assembler.accept(event(0));
    const complete = assembler.accept(event(1));
    const input = event(0);
    const nested = room(0);
    const equivalent = {
      ...input,
      part: {
        ...input.part,
        rooms: [
          { ...nested, settings: Object.fromEntries(Object.entries(nested.settings).reverse()) },
        ],
      },
    };

    expect(assembler.accept(equivalent)).toBeUndefined();
    expect(() =>
      assembler.accept({ ...input, part: { ...input.part, rooms: [{ ...nested, locked: true }] } }),
    ).toThrow(ProtocolValidationError);
    expect(assembler.snapshot).toEqual(complete);
  });

  it("preserves publication and pending progress when malformed or stale parts arrive", () => {
    const assembler = new LobbyAssembler();
    assembler.accept(event(0, "1"));
    const complete = assembler.accept(event(1, "1"));
    assembler.accept(event(0, "2"));
    const invalid = event(1, "3");

    expect(() =>
      assembler.accept({ ...invalid, part: { ...invalid.part, rooms: [room(0), room(0)] } }),
    ).toThrow(ProtocolValidationError);
    expect(assembler.accept(event(1, "0"))).toBeUndefined();

    expect(assembler.snapshot).toEqual(complete);
    expect(assembler.accept(event(1, "2"))?.revision).toBe("2");
  });

  it("retains only one bounded set when thousands of partial revisions supersede each other", () => {
    const assembler = new LobbyAssembler();
    for (let revision = 0; revision < 2000; revision++) {
      expect(assembler.accept(event(0, String(revision)))).toBeUndefined();
    }

    expect(assembler.snapshot).toBeUndefined();
    expect(assembler["pending"]?.parts.size).toBe(1);
    expect(assembler["pending"]?.revision).toBe("1999");
    expect(assembler.accept(event(1, "1999"))?.rooms).toEqual([room(0), room(1)]);
  });

  it("cancels partial assembly on reset without joining old parts to a restarted server", () => {
    const assembler = new LobbyAssembler();
    assembler.accept(event(0));

    assembler.reset();
    expect(assembler.accept(event(1))).toBeUndefined();

    expect(assembler.snapshot).toBeUndefined();
    expect(assembler.accept(event(0))?.rooms).toEqual([room(0), room(1)]);
  });
});
