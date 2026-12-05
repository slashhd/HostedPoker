import { configuration } from "../config";
import type {
  CommandId,
  HandId,
  PlayerAction,
  ProtocolError,
  Revision,
  RoomAccessUpdate,
  RoomSettings,
  RoomSnapshot,
  ServerMessage,
  TurnId,
} from "../types/generated/protocol";
import { ProtocolValidationError, parseClientMessage } from "../types/protocol";
import type { RoomKey } from "./room-api";
import { type GameIssue, settingsRejection } from "./table-command-issues";

export type ActionContext = {
  readonly revision: Revision;
  readonly handId: HandId;
  readonly turnId: TurnId;
};

type Mutation =
  | { readonly type: "leave_room" }
  | {
      readonly type: "update_settings";
      readonly settings: RoomSettings;
      readonly access?: RoomAccessUpdate;
    }
  | { readonly type: "start" }
  | { readonly type: "resume" }
  | { readonly type: "skip_result"; readonly handId: HandId }
  | ({ readonly type: "player_action"; readonly action: PlayerAction } & ActionContext);

export type TableCommandState = {
  readonly pending: Mutation["type"] | undefined;
  readonly issue: string | undefined;
  readonly settingsIssue: string | undefined;
  readonly settingsSavedRevision: Revision | undefined;
  readonly gameIssue: GameIssue | undefined;
};

export const initialCommandState: TableCommandState = {
  pending: undefined,
  issue: undefined,
  settingsIssue: undefined,
  settingsSavedRevision: undefined,
  gameIssue: undefined,
};

type Callbacks = {
  readonly onChange: (state: TableCommandState) => void;
  readonly onLeft: () => void;
  readonly onTimeout: (message: string) => void;
};

export function createTableCommands(
  socket: Pick<WebSocket, "readyState" | "send">,
  room: RoomKey,
  callbacks: Callbacks,
) {
  let state = initialCommandState;
  let pending: { readonly id: CommandId; readonly type: Mutation["type"] } | undefined;
  let acceptedRevision: Revision | undefined;
  let revision = -1n;
  let snapshot: RoomSnapshot | undefined;
  let timeout: number | undefined;
  let active = true;

  function publish(next: TableCommandState) {
    state = next;
    callbacks.onChange(state);
  }

  function clearPending() {
    window.clearTimeout(timeout);
    pending = undefined;
    acceptedRevision = undefined;
  }

  function fail(message: string, error?: ProtocolError) {
    const type = pending?.type;
    clearPending();
    switch (type) {
      case "leave_room":
        publish({ ...state, pending: undefined, issue: message });
        break;
      case "update_settings":
        publish({ ...state, pending: undefined, settingsIssue: message });
        break;
      case "start":
      case "player_action":
      case "resume":
      case "skip_result":
        publish({
          ...state,
          pending: undefined,
          gameIssue:
            error === undefined ? { kind: "transport", message } : { kind: "rejected", error },
        });
        break;
      case undefined:
        break;
      default: {
        const exhaustive: never = type;
        return exhaustive;
      }
    }
  }

  function completeMutation() {
    if (acceptedRevision === undefined || revision < BigInt(acceptedRevision)) return;
    const savedRevision = acceptedRevision;
    clearPending();
    publish({
      ...state,
      pending: undefined,
      settingsSavedRevision: state.pending === "update_settings" ? savedRevision : undefined,
    });
  }

  function send(mutation: Mutation) {
    if (!active || revision < 0n || pending !== undefined || socket.readyState !== WebSocket.OPEN)
      return;
    const commandId = crypto.randomUUID();
    try {
      const command = parseClientMessage({
        ...mutation,
        roomId: room.roomId,
        incarnationId: room.incarnationId,
        protocolVersion: configuration.protocolVersion,
        commandId,
      });
      pending = { id: command.commandId, type: mutation.type };
      publish({ ...initialCommandState, pending: mutation.type });
      socket.send(JSON.stringify(command));
    } catch (error) {
      if (!(error instanceof ProtocolValidationError || error instanceof DOMException)) throw error;
      clearPending();
      const message =
        "The request could not be sent. Check your settings and connection, then try again.";
      publish({
        ...initialCommandState,
        issue: mutation.type === "leave_room" ? message : undefined,
        settingsIssue: mutation.type === "update_settings" ? message : undefined,
        gameIssue:
          mutation.type !== "leave_room" && mutation.type !== "update_settings"
            ? { kind: "transport", message }
            : undefined,
      });
      return;
    }
    timeout = window.setTimeout(
      () =>
        callbacks.onTimeout(
          mutation.type === "leave_room"
            ? "The server did not confirm your departure. Reconnect to check your seat."
            : mutation.type === "update_settings"
              ? "Settings were not confirmed. Reconnect to check the current settings before trying again."
              : "The game request was not confirmed. Reconnect to check the table before trying again.",
        ),
      8_000,
    );
  }

  return {
    leave: () => send({ type: "leave_room" }),
    saveSettings: (settings: RoomSettings, access?: RoomAccessUpdate) =>
      send({ type: "update_settings", settings, ...(access === undefined ? {} : { access }) }),
    skipResult: (handId: HandId) => send({ type: "skip_result", handId }),
    startHand: (): void => send({ type: "start" }),
    retrySettlement: (): void => send({ type: "resume" }),
    act: (action: PlayerAction, context: ActionContext): void => {
      if (!active || snapshot === undefined || pending !== undefined) return;
      if (
        context.revision !== snapshot.revision ||
        context.handId !== snapshot.handId ||
        context.turnId !== snapshot.turn?.turnId ||
        snapshot.turn.playerId !== snapshot.recipient.playerId
      ) {
        publish({ ...state, gameIssue: { kind: "stale_context" } });
        return;
      }
      send({ type: "player_action", action, ...context });
    },
    observeSnapshot: (next: RoomSnapshot) => {
      if (
        next.roomId !== room.roomId ||
        next.incarnationId !== room.incarnationId ||
        BigInt(next.revision) < revision
      )
        return;
      snapshot = next;
      revision = BigInt(next.revision);
      completeMutation();
    },
    result: (message: Extract<ServerMessage, { type: "command_result" }>) => {
      if (pending === undefined || message.commandId !== pending.id) return;
      switch (message.status.type) {
        case "accepted":
          switch (pending.type) {
            case "leave_room":
              clearPending();
              publish({ ...state, pending: undefined });
              callbacks.onLeft();
              break;
            case "update_settings":
            case "start":
            case "player_action":
            case "resume":
            case "skip_result":
              acceptedRevision = message.revision;
              completeMutation();
              break;
            default: {
              const exhaustive: never = pending.type;
              return exhaustive;
            }
          }
          break;
        case "rejected":
          fail(
            pending.type === "leave_room"
              ? "The server refused to release your seat. Try again."
              : settingsRejection(message.status.error),
            message.status.error,
          );
          break;
        default: {
          const exhaustive: never = message.status;
          return exhaustive;
        }
      }
    },
    reject: (error: ProtocolError) => {
      if (pending === undefined || pending.type === "leave_room" || acceptedRevision !== undefined)
        return false;
      fail(settingsRejection(error), error);
      return true;
    },
    disconnect: (message: string) => {
      active = false;
      fail(message);
    },
    dispose: () => {
      active = false;
      clearPending();
    },
  };
}
