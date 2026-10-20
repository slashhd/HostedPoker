import { describe, expect, it } from "vitest";
import fixtures from "./generated/fixtures.json";
import { LobbyAssembler } from "./lobby";
import { event, room } from "./lobby-test-support";
import { ProtocolValidationError } from "./protocol";

describe("bounded atomic lobby assembly", () => {
  it.each([65_535, 65_536, 65_537])(
    "enforces actual serialized UTF-8 boundary at %i bytes",
    (size) => {
      const input = event();
      const empty = {
        ...input,
        part: { ...input.part, partCount: 1, totalRooms: 1, rooms: [{ ...room(0), name: "" }] },
      };
      const overhead = new TextEncoder().encode(JSON.stringify(empty)).length;
      const sized = {
        ...empty,
        part: { ...empty.part, rooms: [{ ...room(0), name: "x".repeat(size - overhead) }] },
      };
      expect(new TextEncoder().encode(JSON.stringify(sized)).length).toBe(size);
      const accept = () => new LobbyAssembler().accept(sized);
      if (size <= 65_536) expect(accept()?.rooms).toHaveLength(1);
      else expect(accept).toThrow(ProtocolValidationError);
    },
  );

  it("publishes only when the whole revision arrives out of order", () => {
    const assembler = new LobbyAssembler();
    expect(assembler.accept(event(1))).toBeUndefined();
    expect(assembler.snapshot).toBeUndefined();
    expect(assembler.accept(event(0))).toEqual({ revision: "0", rooms: [room(0), room(1)] });
  });

  it("keeps published state while a newer set supersedes an incomplete older set", () => {
    const assembler = new LobbyAssembler();
    assembler.accept(event(0));
    const initial = assembler.accept(event(1));
    assembler.accept(event(0, "1"));
    assembler.accept(event(1, "2"));
    expect(assembler.snapshot).toEqual(initial);
    expect(assembler.accept(event(1, "1"))).toBeUndefined();
    expect(assembler.accept(event(0, "2"))).toEqual({ revision: "2", rooms: [room(0), room(1)] });
    expect(assembler.accept(event(0))).toBeUndefined();
  });

  it("handles equivalent duplicates idempotently but rejects conflicting duplicates", () => {
    const assembler = new LobbyAssembler();
    const input = event();
    assembler.accept(input);
    const reordered = { ...input, part: Object.fromEntries(Object.entries(input.part).reverse()) };
    expect(assembler.accept(reordered)).toBeUndefined();
    expect(() => assembler.accept({ ...input, part: { ...input.part, rooms: [room(3)] } })).toThrow(
      ProtocolValidationError,
    );
    assembler.accept(event(1));
    expect(assembler.accept(input)).toBeUndefined();
    expect(() => assembler.accept({ ...input, part: { ...input.part, totalRooms: 3 } })).toThrow(
      ProtocolValidationError,
    );
  });

  it("discards connection context on reset and accepts revision zero after max revision", () => {
    const assembler = new LobbyAssembler();
    assembler.accept(event(0, "18446744073709551615"));
    assembler.accept(event(1, "18446744073709551615"));
    assembler.reset();
    expect(assembler.snapshot).toBeUndefined();
    assembler.accept(event(1));
    expect(assembler.snapshot).toBeUndefined();
    expect(assembler.accept(event(0))?.rooms).toHaveLength(2);
  });

  it("publishes the empty lobby as exactly one part", () => {
    const assembler = new LobbyAssembler();
    const input = event();
    expect(
      assembler.accept({
        ...input,
        part: { ...input.part, partCount: 1, totalRooms: 0, rooms: [] },
      }),
    ).toEqual({ revision: "0", rooms: [] });
  });

  it("reconstructs all 128 unique rooms in part order", () => {
    const assembler = new LobbyAssembler();
    for (let index = 127; index >= 0; index--) {
      const input = event(index);
      const result = assembler.accept({
        ...input,
        type: "lobby_updated",
        part: { ...input.part, partCount: 128, totalRooms: 128 },
      });
      expect(result?.rooms.length).toBe(index === 0 ? 128 : undefined);
    }
    expect(assembler.snapshot?.rooms).toEqual(
      Array.from({ length: 128 }, (_, index) => room(index)),
    );
  });

  it.each([
    { partIndex: -1 },
    { partIndex: 128 },
    { partIndex: 2 },
    { partIndex: 0.5 },
    { partCount: 0 },
    { partCount: 129 },
    { partCount: 3 },
    { totalRooms: 129 },
    { totalRooms: -1 },
    { totalRooms: 0 },
    { rooms: [] },
    { rooms: Array.from({ length: 129 }, (_, index) => room(index)) },
    { passwordHash: "not public" },
    { revision: "01" },
    { revision: 0 },
  ])("rejects malformed part metadata or oversized room lists: %j", (override) => {
    const input = event();
    expect(() =>
      new LobbyAssembler().accept({ ...input, part: { ...input.part, ...override } }),
    ).toThrow(ProtocolValidationError);
  });

  it("rejects duplicate room IDs across parts without publishing", () => {
    const assembler = new LobbyAssembler();
    assembler.accept(event());
    const second = event(1);
    expect(() =>
      assembler.accept({ ...second, part: { ...second.part, rooms: [room(0)] } }),
    ).toThrow(ProtocolValidationError);
    expect(assembler.snapshot).toBeUndefined();
  });

  it("rejects duplicate room IDs within one part even with different incarnations", () => {
    const input = event();
    const first = room(0);
    expect(() =>
      new LobbyAssembler().accept({
        ...input,
        part: {
          ...input.part,
          partCount: 1,
          rooms: [first, { ...first, incarnationId: room(1).incarnationId }],
        },
      }),
    ).toThrow(ProtocolValidationError);
  });

  it.each(["passwordHash", "privateCards", "accounts"])(
    "rejects private summary field %s",
    (field) => {
      const input = event();
      expect(() =>
        new LobbyAssembler().accept({
          ...input,
          part: { ...input.part, rooms: [{ ...room(0), [field]: [] }] },
        }),
      ).toThrow(ProtocolValidationError);
    },
  );

  it("rejects a completed set whose sum does not match totalRooms", () => {
    const assembler = new LobbyAssembler();
    for (const index of [0, 1]) {
      const input = event(index);
      const accept = () => assembler.accept({ ...input, part: { ...input.part, totalRooms: 3 } });
      if (index === 0) expect(accept()).toBeUndefined();
      else expect(accept).toThrow(ProtocolValidationError);
    }
    expect(assembler.snapshot).toBeUndefined();
  });

  it("bounds serialized input and rejects non-lobby events and the old whole-snapshot shape", () => {
    const input = event();
    const large = room(0);
    const assembler = new LobbyAssembler();
    expect(() =>
      assembler.accept({
        ...input,
        part: { ...input.part, rooms: [{ ...large, name: "x".repeat(65536) }] },
      }),
    ).toThrow(ProtocolValidationError);
    expect(() => assembler.accept(fixtures.server[0])).toThrow(ProtocolValidationError);
    expect(() =>
      assembler.accept({
        type: "lobby_snapshot",
        protocolVersion: 1,
        snapshot: { revision: "0", rooms: [] },
      }),
    ).toThrow(ProtocolValidationError);
  });
});
