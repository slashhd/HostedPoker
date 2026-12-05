import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import fixtures from "../types/generated/fixtures.json";
import type { RoomSnapshot } from "../types/generated/protocol";
import { parseClientMessage, parseServerMessage } from "../types/protocol";
import { createTableCommands, initialCommandState } from "./table-commands";

function fixtureSnapshot(): RoomSnapshot {
  for (const value of fixtures.server) {
    const message = parseServerMessage(value);
    if (message.type === "room_snapshot") return message.snapshot;
  }
  throw new Error("Missing room snapshot fixture");
}

function snapshotFrom(value: unknown): RoomSnapshot {
  const message = parseServerMessage({
    type: "room_snapshot",
    protocolVersion: 1,
    snapshot: value,
  });
  if (message.type !== "room_snapshot") throw new Error("Invalid snapshot fixture");
  return message.snapshot;
}

const snapshot = snapshotFrom({ ...fixtureSnapshot(), revision: "0" });
const action = parseClientMessage(fixtures.client[3]);
if (action.type !== "player_action") throw new Error("Missing action fixture");
const context = { revision: action.revision, handId: action.handId, turnId: action.turnId };
const playing: RoomSnapshot = {
  ...snapshot,
  revision: context.revision,
  handId: context.handId,
  turn: {
    turnId: action.turnId,
    playerId: snapshot.recipient.playerId,
    deadline: snapshot.serverTime,
  },
};

function harness(authority = snapshot) {
  let state = initialCommandState;
  const send = vi.fn<(data: string | ArrayBufferLike | Blob | ArrayBufferView) => void>();
  const onLeft = vi.fn();
  const onTimeout = vi.fn();
  const commands = createTableCommands({ readyState: WebSocket.OPEN, send }, authority, {
    onChange: (next) => {
      state = next;
    },
    onLeft,
    onTimeout,
  });
  const result = (
    revision = authority.revision,
    status: unknown = { type: "accepted" },
    id?: string,
  ) => {
    const data = send.mock.lastCall?.[0];
    if (typeof data !== "string") throw new Error("No command sent");
    const command = parseClientMessage(JSON.parse(data));
    const message = parseServerMessage({
      type: "command_result",
      protocolVersion: 1,
      commandId: id ?? command.commandId,
      revision,
      status,
    });
    if (message.type !== "command_result") throw new Error("Invalid result fixture");
    commands.result(message);
  };
  return { commands, send, onLeft, onTimeout, result, state: () => state };
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.stubGlobal("window", globalThis);
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe("table command transport", () => {
  it("requires snapshot authority and keeps one pending slot across all mutations", () => {
    const h = harness();
    h.commands.startHand();
    expect(h.send).not.toHaveBeenCalled();
    h.commands.observeSnapshot(snapshot);
    h.commands.startHand();
    h.commands.retrySettlement();
    h.commands.leave();
    h.commands.saveSettings(snapshot.settings);
    expect(h.send).toHaveBeenCalledTimes(1);
    expect(h.state().pending).toBe("start");
  });

  it.each(["start", "resume", "player_action"] as const)(
    "sends %s with exact authority and a UUID",
    (type) => {
      const h = harness(playing);
      h.commands.observeSnapshot(playing);
      switch (type) {
        case "start":
          h.commands.startHand();
          break;
        case "resume":
          h.commands.retrySettlement();
          break;
        case "player_action":
          h.commands.act(action.action, context);
          break;
      }
      const data = h.send.mock.lastCall?.[0];
      if (typeof data !== "string") throw new Error("No command sent");
      const sent = parseClientMessage(JSON.parse(data));
      expect(sent).toMatchObject({
        type,
        roomId: playing.roomId,
        incarnationId: playing.incarnationId,
      });
      expect(sent.commandId).toMatch(
        /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/,
      );
      if (type === "player_action")
        expect(sent).toMatchObject({ ...context, action: action.action });
    },
  );

  it.each(["ack-first", "snapshot-first"])(
    "waits for matching ACK and authoritative revision with %s",
    (order) => {
      const h = harness();
      h.commands.observeSnapshot(snapshot);
      h.commands.startHand();
      const next = { ...snapshot, revision: action.revision };
      h.result(next.revision, { type: "accepted" }, "00000000-0000-0000-0000-000000000099");
      expect(h.state().pending).toBe("start");
      if (order === "ack-first") h.result(next.revision);
      else h.commands.observeSnapshot(next);
      expect(h.state().pending).toBe("start");
      if (order === "ack-first") h.commands.observeSnapshot(next);
      else h.result(next.revision);
      expect(h.state().pending).toBeUndefined();
      expect(h.state().settingsSavedRevision).toBeUndefined();
    },
  );

  it("completes a no-op Resume at the already observed revision", () => {
    const h = harness();
    h.commands.observeSnapshot(snapshot);
    h.commands.retrySettlement();
    h.result();
    expect(h.state().pending).toBeUndefined();
  });

  it.each(["generic", "result"])(
    "surfaces typed %s errors and permits the next explicit command",
    (path) => {
      const h = harness(playing);
      h.commands.observeSnapshot(playing);
      h.commands.act(action.action, context);
      const error = { type: "STALE_TURN" } as const;
      if (path === "generic") expect(h.commands.reject(error)).toBe(true);
      else h.result(playing.revision, { type: "rejected", error });
      expect(h.state()).toMatchObject({
        pending: undefined,
        gameIssue: { kind: "rejected", error },
      });
      h.commands.retrySettlement();
      expect(h.send).toHaveBeenCalledTimes(2);
    },
  );

  it.each(["revision", "hand", "turn", "recipient"])(
    "discards stale %s action context without sending",
    (field) => {
      const h = harness(playing);
      const next = snapshotFrom({
        ...playing,
        revision: field === "revision" ? snapshot.revision : playing.revision,
        handId: field === "hand" ? null : playing.handId,
        turn: field === "turn" ? null : playing.turn,
        recipient:
          field === "recipient"
            ? { ...playing.recipient, playerId: "00000000-0000-0000-0000-000000000099" }
            : playing.recipient,
      });
      h.commands.observeSnapshot(next);
      h.commands.act(action.action, context);
      expect(h.send).not.toHaveBeenCalled();
      expect(h.state().gameIssue).toEqual({ kind: "stale_context" });
    },
  );

  it("ignores older and foreign snapshots while retaining exact action context", () => {
    const h = harness(playing);
    h.commands.observeSnapshot(playing);
    h.commands.observeSnapshot(snapshot);
    h.commands.observeSnapshot(
      snapshotFrom({ ...playing, incarnationId: "00000000-0000-0000-0000-000000000099" }),
    );
    h.commands.act(action.action, context);
    expect(h.state().pending).toBe("player_action");
  });

  it("times out once without resending and stays inactive after disconnect", () => {
    const h = harness();
    h.commands.observeSnapshot(snapshot);
    h.commands.retrySettlement();
    vi.advanceTimersByTime(8_000);
    expect(h.onTimeout).toHaveBeenCalledTimes(1);
    h.commands.disconnect("Connection lost");
    h.commands.retrySettlement();
    vi.advanceTimersByTime(16_000);
    expect(h.send).toHaveBeenCalledTimes(1);
    expect(h.state()).toMatchObject({
      pending: undefined,
      gameIssue: { kind: "transport", message: "Connection lost" },
    });
  });

  it("preserves settings confirmation only after authoritative revision", () => {
    const h = harness();
    h.commands.observeSnapshot(snapshot);
    h.commands.saveSettings(snapshot.settings);
    h.result(action.revision);
    expect(h.state().pending).toBe("update_settings");
    h.commands.observeSnapshot({ ...snapshot, revision: action.revision });
    expect(h.state().settingsSavedRevision).toBe(action.revision);
  });

  it("preserves immediate departure on matching accepted leave result", () => {
    const h = harness();
    h.commands.observeSnapshot(snapshot);
    h.commands.leave();
    h.result();
    expect(h.onLeft).toHaveBeenCalledOnce();
    expect(h.state().pending).toBeUndefined();
  });
});
