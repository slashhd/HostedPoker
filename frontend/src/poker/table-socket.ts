import { useEffect, useRef, useState } from "react";
import { configuration } from "../config";
import type {
  HandId,
  PlayerAction,
  PlayerId,
  RoomSnapshot,
  ServerMessage,
} from "../types/generated/protocol";
import { parseClientMessage, parseServerMessage } from "../types/protocol";
import type { RoomKey } from "./room-api";
import type { SubmitRoomSettings } from "./settings-draft";
import { type ActionContext, createTableCommands, initialCommandState } from "./table-commands";

type TableState =
  | { readonly kind: "connecting" }
  | { readonly kind: "open"; readonly snapshot: RoomSnapshot }
  | { readonly kind: "offline"; readonly message: string };

type Subscription = {
  readonly room: RoomKey;
  readonly playerId: PlayerId;
  readonly csrfToken: string;
  readonly onLeft: () => void;
};

function subscribeRoom(socket: WebSocket, room: RoomKey) {
  const command = parseClientMessage({
    type: "subscribe_room",
    roomId: room.roomId,
    incarnationId: room.incarnationId,
    protocolVersion: configuration.protocolVersion,
    commandId: crypto.randomUUID(),
  });
  socket.send(JSON.stringify(command));
}

export function useTableSocket({ room, playerId, csrfToken, onLeft }: Subscription) {
  const [state, setState] = useState<TableState>({ kind: "connecting" });
  const [helloId, setHelloId] = useState(() => crypto.randomUUID());
  const [commands, setCommands] = useState(initialCommandState);
  const requestLeave = useRef<() => void>(() => undefined);
  const requestSettings = useRef<SubmitRoomSettings>(() => undefined);
  const gameCommands = useRef<ReturnType<typeof createTableCommands> | undefined>(undefined);

  useEffect(() => {
    const url = new URL("/ws", window.location.href);
    url.protocol = url.protocol === "https:" ? "wss:" : "ws:";
    const socket = new WebSocket(url, "openholdem.v1");
    let revision = -1n;
    let welcomed = false;
    let closing = false;
    const mutations = createTableCommands(socket, room, {
      onChange: setCommands,
      onLeft,
      onTimeout: disconnect,
    });
    const handshakeTimeout = window.setTimeout(
      () => disconnect("The table did not respond."),
      8_000,
    );

    function disconnect(message: string) {
      if (closing) return;
      closing = true;
      window.clearTimeout(handshakeTimeout);
      mutations.disconnect(message);
      setState({ kind: "offline", message });
      socket.close();
    }

    socket.addEventListener("open", () => {
      if (closing) return;
      const hello = parseClientMessage({
        type: "hello",
        protocolVersion: configuration.protocolVersion,
        commandId: helloId,
        csrfToken,
      });
      socket.send(JSON.stringify(hello));
    });
    socket.addEventListener("close", () => disconnect("Connection to the table was lost."));
    socket.addEventListener("message", (event: MessageEvent<unknown>) => {
      if (closing) return;
      let message: ServerMessage;
      try {
        if (typeof event.data !== "string" || event.data.length > 65_536) {
          disconnect("The server sent an unreadable table update.");
          return;
        }
        const data: unknown = JSON.parse(event.data);
        message = parseServerMessage(data);
      } catch (error) {
        if (!(error instanceof Error)) throw error;
        disconnect("The server sent an unreadable table update.");
        return;
      }
      switch (message.type) {
        case "welcome":
          if (!welcomed && message.playerId === playerId) {
            welcomed = true;
            subscribeRoom(socket, room);
          } else {
            disconnect("The session did not match. Reload the page to check it.");
          }
          break;
        case "room_snapshot":
        case "room_updated": {
          const view = message.snapshot;
          if (
            welcomed &&
            view.roomId === room.roomId &&
            view.incarnationId === room.incarnationId &&
            view.recipient.playerId === playerId &&
            BigInt(view.revision) >= revision
          ) {
            revision = BigInt(view.revision);
            window.clearTimeout(handshakeTimeout);
            setState({ kind: "open", snapshot: view });
            mutations.observeSnapshot(view);
          }
          break;
        }
        case "command_result":
          mutations.result(message);
          break;
        case "room_closed":
          if (message.roomId === room.roomId && message.incarnationId === room.incarnationId)
            onLeft();
          break;
        case "error":
          if (mutations.reject(message.error)) break;
          disconnect(
            revision < 0n
              ? "This table or your seat is no longer available."
              : "The server rejected the table request.",
          );
          break;
        case "lobby_snapshot":
        case "lobby_updated":
          break;
      }
    });

    requestLeave.current = mutations.leave;
    requestSettings.current = mutations.saveSettings;
    gameCommands.current = mutations;

    return () => {
      closing = true;
      requestLeave.current = () => undefined;
      requestSettings.current = () => undefined;
      gameCommands.current = undefined;
      window.clearTimeout(handshakeTimeout);
      mutations.dispose();
      socket.close();
    };
  }, [room, playerId, csrfToken, onLeft, helloId]);

  return {
    state,
    leaving: commands.pending === "leave_room",
    issue: commands.issue,
    savingSettings: commands.pending === "update_settings",
    settingsIssue: commands.settingsIssue,
    settingsSaved: commands.settingsSavedRevision !== undefined,
    settingsSavedRevision: commands.settingsSavedRevision,
    playingCommand:
      commands.pending === "start" ||
      commands.pending === "player_action" ||
      commands.pending === "skip_result" ||
      commands.pending === "resume",
    gameIssue: commands.gameIssue,
    startHand: (): void => gameCommands.current?.startHand(),
    act: (action: PlayerAction, context: ActionContext): void =>
      gameCommands.current?.act(action, context),
    retrySettlement: (): void => gameCommands.current?.retrySettlement(),
    leave: () => requestLeave.current(),
    saveSettings: (...input: Parameters<SubmitRoomSettings>): void =>
      requestSettings.current(...input),
    skipResult: (handId: HandId): void => gameCommands.current?.skipResult(handId),
    reconnect: () => {
      setState({ kind: "connecting" });
      setCommands(initialCommandState);
      setHelloId(crypto.randomUUID());
    },
  };
}
