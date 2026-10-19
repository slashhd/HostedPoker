import { describe, expect, it } from "vitest";
import fixtures from "./generated/fixtures.json";
import {
  ProtocolValidationError,
  parseClientMessage,
  parseRestRequest,
  parseRestResponse,
  parseServerMessage,
} from "./protocol";

const action = {
  protocolVersion: 1,
  commandId: "00000000-0000-0000-0000-000000000001",
  type: "player_action",
  roomId: "00000000-0000-0000-0000-000000000002",
  incarnationId: "00000000-0000-0000-0000-000000000003",
  handId: "00000000-0000-0000-0000-000000000004",
  turnId: "00000000-0000-0000-0000-000000000005",
  revision: "0",
  action: { type: "raise", toAmount: "9007199254740993", paymentSelection: null },
} as const;

describe("generated protocol boundary", () => {
  it("rejects player actions when the observed revision is missing", () => {
    const { revision: _revision, ...input } = action;

    expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);
  });

  it.each([0, -1, "-1", "01", "18446744073709551616"])(
    "rejects player actions when the observed revision is %j",
    (revision) => {
      const input = { ...action, revision };

      expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);
    },
  );

  it.each(["0", "18446744073709551615"])(
    "preserves the exact observed revision when it is %s",
    (revision) => {
      const input = { ...action, revision };

      expect(parseClientMessage(input)).toEqual(input);
    },
  );

  it("distinguishes unavailable guest history when the typed error is returned", () => {
    const input = { type: "error", protocolVersion: 1, error: { type: "GUEST_STATS_UNAVAILABLE" } };

    expect(parseRestResponse(input)).toEqual(input);
    expect(() => parseRestResponse({ ...input, error: { ...input.error, stats: {} } })).toThrow(
      ProtocolValidationError,
    );
  });
  it.each([
    ["client", fixtures.client, parseClientMessage],
    ["server", fixtures.server, parseServerMessage],
    ["rest request", fixtures.restRequest, parseRestRequest],
    ["rest response", fixtures.restResponse, parseRestResponse],
  ] as const)("accepts serialized Rust %s fixtures when valid", (_name, inputs, parse) => {
    const values = inputs.map((input) => parse(input));

    expect(values).toEqual(inputs);
  });

  it("preserves exact money when it exceeds JavaScript integer precision", () => {
    const parsed = parseClientMessage(action);

    expect(parsed).toMatchObject({ action: { toAmount: "9007199254740993" } });
  });

  it("rejects an unsafe JSON number above 2^53 after decoding", () => {
    const serialized = JSON.stringify({
      ...action,
      action: { ...action.action, toAmount: 9007199254740994 },
    });
    const input: unknown = JSON.parse(serialized);

    expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);
  });

  it.each([9007199254740992, 0, "9223372036854775808", "-1", "01", "+1", "1.0", "1e2", "1\n", ""])(
    "rejects malformed or numeric money when toAmount is %j",
    (toAmount) => {
      const input = { ...action, action: { ...action.action, toAmount } };

      expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);
    },
  );

  it.each([
    { ...action, protocolVersion: 2 },
    { ...action, playerId: action.commandId },
    { ...action, principal: action.commandId },
    { ...action, commandId: `${action.commandId}\n` },
    { ...action, action: { ...action.action, award: "1000" } },
    { ...action, action: { ...action.action, outcome: "won" } },
    { ...action, action: { type: "fold", toAmount: "1" } },
    { ...action, action: { type: "check", paymentSelection: null } },
    { ...action, action: { type: "raise", toAmount: "1" } },
    null,
  ])("rejects unsafe command fields when input is %j", (input) => {
    expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);
  });

  it.each([0, 2, 4294967295])(
    "returns the stable version error when the major is %j",
    (version) => {
      const input = { ...action, protocolVersion: version };

      expect(() => parseClientMessage(input)).toThrow(
        expect.objectContaining({ code: "PROTOCOL_MISMATCH" }),
      );
    },
  );

  it.each(["0", "9223372036854775807"])(
    "preserves bounded money when toAmount is %s",
    (toAmount) => {
      const input = { ...action, action: { ...action.action, toAmount } };

      expect(parseClientMessage(input)).toEqual(input);
    },
  );

  it.each([null, "1", -1, 1.5, 4294967296, undefined])(
    "returns INVALID_MESSAGE when the version is malformed: %j",
    (protocolVersion) => {
      const input = { ...action, protocolVersion };

      expect(() => parseClientMessage(input)).toThrow(
        expect.objectContaining({ code: "INVALID_MESSAGE" }),
      );
    },
  );

  it("preserves rejected input when unknown fields are present", () => {
    const input = { ...action, action: { ...action.action, award: "1000" } };
    const original = structuredClone(input);

    expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);

    expect(input).toEqual(original);
  });

  it.each([0, 4294967295])("accepts bounded chip counts when count is %j", (count) => {
    const input = {
      ...action,
      action: { type: "call", paymentSelection: [{ denomination: "1", count }] },
    };

    expect(parseClientMessage(input)).toEqual(input);
  });

  it.each([-1, 4294967296, 0.5, "1"])("rejects invalid chip counts when count is %j", (count) => {
    const input = {
      ...action,
      action: { type: "call", paymentSelection: [{ denomination: "1", count }] },
    };

    expect(() => parseClientMessage(input)).toThrow(ProtocolValidationError);
  });
});
