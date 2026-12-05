import { describe, expect, it } from "vitest";
import fixtures from "./generated/fixtures.json";
import { ProtocolValidationError, parseRestResponse, parseServerMessage } from "./protocol";

describe("safe server projections", () => {
  const message = fixtures.server[3];
  const snapshot = message?.snapshot;

  it("preserves recipient cards and exact public balances when a snapshot is valid", () => {
    const parsed = parseServerMessage(message);

    expect(parsed).toMatchObject({
      snapshot: {
        recipient: { ownCards: ["As", "Kh"] },
        seats: [{ stack: "9007199254740993" }],
        revision: "18446744073709551615",
        potInventory: [{ denomination: "5", count: 2 }],
        showdownReveals: [],
      },
    });
  });

  it.each([undefined, [{ denomination: 5, count: 2 }], [{ denomination: "5", count: -2 }]])(
    "rejects missing or malformed physical pot inventory %j",
    (potInventory) => {
      const input = { ...message, snapshot: { ...snapshot, potInventory } };

      expect(() => parseServerMessage(input)).toThrow(ProtocolValidationError);
    },
  );

  it.each(["deck", "seed", "burns", "pendingOutcome"])(
    "rejects authoritative state when snapshot contains %s",
    (field) => {
      const input = { ...message, snapshot: { ...snapshot, [field]: ["Qc", "Qh"] } };

      expect(() => parseServerMessage(input)).toThrow(ProtocolValidationError);
    },
  );

  it("rejects opponent cards when attached to public seats", () => {
    const input = {
      ...message,
      snapshot: {
        ...snapshot,
        seats: snapshot?.seats?.map((seat) => ({ ...seat, holeCards: ["Qc", "Qh"] })),
      },
    };

    expect(() => parseServerMessage(input)).toThrow(ProtocolValidationError);
  });

  it.each(["As\n", "AX", "10h"])("rejects malformed visible cards when face is %j", (face) => {
    const input = { ...message, snapshot: { ...snapshot, board: [face] } };

    expect(() => parseServerMessage(input)).toThrow(ProtocolValidationError);
  });

  it.each(["-9223372036854775807", "0", "9223372036854775807"])(
    "preserves signed exact results when net is %s",
    (net) => {
      const completed = fixtures.server[9];
      const input = {
        ...completed,
        snapshot: {
          ...completed?.snapshot,
          lastResult: {
            ...completed?.snapshot?.lastResult,
            players: completed?.snapshot?.lastResult?.players.map((player) => ({ ...player, net })),
          },
        },
      };

      expect(parseServerMessage(input)).toEqual(input);
    },
  );

  it.each(["18446744073709551616", "-1", "01", 9007199254740994])(
    "rejects invalid revisions when revision is %j",
    (revision) => {
      const input = { ...message, snapshot: { ...snapshot, revision } };

      expect(() => parseServerMessage(input)).toThrow(ProtocolValidationError);
    },
  );

  it.each(["-9223372036854775808", "9223372036854775808", "-0", "-01", 0])(
    "rejects out-of-domain signed results when net is %j",
    (net) => {
      const completed = fixtures.server[9];
      const input = {
        ...completed,
        snapshot: {
          ...completed?.snapshot,
          lastResult: {
            ...completed?.snapshot?.lastResult,
            players: completed?.snapshot?.lastResult?.players.map((player) => ({ ...player, net })),
          },
        },
      };

      expect(() => parseServerMessage(input)).toThrow(ProtocolValidationError);
    },
  );

  it.each(["18446744073709551616", "-1", "01", 9007199254740994])(
    "rejects invalid counters when handsPlayed is %j",
    (handsPlayed) => {
      const response = fixtures.restResponse[1];
      const input = { ...response, stats: { ...response?.stats, handsPlayed } };

      expect(() => parseRestResponse(input)).toThrow(ProtocolValidationError);
    },
  );

  it("rejects private credentials when returned as session identity", () => {
    const response = fixtures.restResponse[0];
    const input = { ...response, identity: { ...response?.identity, sessionToken: "forged" } };

    expect(() => parseRestResponse(input)).toThrow(ProtocolValidationError);
  });
});
