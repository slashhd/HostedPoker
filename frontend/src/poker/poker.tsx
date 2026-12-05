import { type Ref, useCallback, useEffect, useRef, useState } from "react";
import type { Session } from "../auth-api";
import { configuration } from "../config";
import type { RoomSummary, SessionIdentity } from "../types/generated/protocol";
import { ProtocolValidationError, parseClientMessage } from "../types/protocol";
import { LobbyView } from "./lobby-view";
import { PlayerStats } from "./player-stats";
import { enterRoom, listRooms, type RoomKey, RoomRequestError } from "./room-api";
import { useTableSocket } from "./table-socket";
import { TableView } from "./table-view";
import "./poker.css";

type SignedIn = Exclude<SessionIdentity, { type: "bootstrap" }>;

type Props = {
  readonly identity: SignedIn;
  readonly csrfToken: Session["csrfToken"];
  readonly signOut: () => void;
  readonly signingOut: boolean;
  readonly sessionError: string | undefined;
  readonly headingRef: Ref<HTMLHeadingElement>;
};

function restoredTable(): RoomKey | undefined {
  if (!window.location.hash.startsWith("#table=")) return undefined;
  const [roomId, incarnationId, extra] = window.location.hash.slice(7).split(":");
  if (extra !== undefined) return undefined;
  try {
    const command = parseClientMessage({
      type: "subscribe_room",
      protocolVersion: configuration.protocolVersion,
      commandId: crypto.randomUUID(),
      roomId,
      incarnationId,
    });
    if (command.type === "subscribe_room")
      return { roomId: command.roomId, incarnationId: command.incarnationId };
    return undefined;
  } catch (error) {
    if (!(error instanceof ProtocolValidationError)) throw error;
    return undefined;
  }
}

export function Poker({
  identity,
  csrfToken,
  signOut,
  signingOut,
  sessionError,
  headingRef,
}: Props) {
  const [table, setTable] = useState<RoomKey | undefined>(restoredTable);
  const [rooms, setRooms] = useState<readonly RoomSummary[]>();
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [issue, setIssue] = useState<string>();
  const [notice, setNotice] = useState<string>();
  const [showStats, setShowStats] = useState(false);
  const statsNavigation = useRef<HTMLButtonElement>(null);
  const request = useRef<AbortController | undefined>(undefined);
  const admitting = useRef(false);

  const refresh = useCallback(() => {
    request.current?.abort();
    const controller = new AbortController();
    request.current = controller;
    setLoading(true);
    setIssue(undefined);
    setRooms(undefined);
    void listRooms(controller.signal).then(
      (result) => {
        if (controller.signal.aborted) return;
        setRooms(result);
        setLoading(false);
      },
      (error: unknown) => {
        if (controller.signal.aborted) return;
        setIssue(error instanceof RoomRequestError ? error.message : "Could not load tables.");
        setLoading(false);
      },
    );
  }, []);

  useEffect(() => {
    refresh();
    return () => request.current?.abort();
  }, [refresh]);

  async function admit(admission: Parameters<typeof enterRoom>[1]) {
    if (admitting.current || signingOut) return;
    admitting.current = true;
    setBusy(true);
    setIssue(undefined);
    setNotice(undefined);
    try {
      const joined = await enterRoom(csrfToken, admission);
      window.history.replaceState(null, "", `#table=${joined.roomId}:${joined.incarnationId}`);
      setTable(joined);
      refresh();
    } catch (error) {
      if (!(error instanceof RoomRequestError) && !(error instanceof ProtocolValidationError))
        throw error;
      setIssue(
        error instanceof RoomRequestError
          ? error.message
          : "Check the table name or code and try again.",
      );
    } finally {
      admitting.current = false;
      setBusy(false);
    }
  }

  const lobby = useCallback(() => {
    window.history.replaceState(null, "", `${window.location.pathname}${window.location.search}`);
    setTable(undefined);
    refresh();
  }, [refresh]);

  const left = useCallback(() => {
    setNotice("You are back in the lobby.");
    lobby();
  }, [lobby]);

  const summary = rooms?.find(
    (room) => room.roomId === table?.roomId && room.incarnationId === table.incarnationId,
  );
  const registered = identity.type === "registered";
  const statsOpen = registered && showStats;

  return (
    <main className="poker" data-protocol-version={configuration.protocolVersion}>
      <header className="poker-header">
        <p className="poker-brand">OpenHoldem</p>
        <div className="poker-bar">
          <p className="identity">{identity.displayName}</p>
          <p className="poker-muted">
            {identity.type === "guest" ? "Guest session" : "Registered account"}
          </p>
          {!table && registered && (
            <nav aria-label="Lobby navigation">
              <button
                ref={statsNavigation}
                className={statsOpen ? "player-stats-nav primary" : "player-stats-nav"}
                type="button"
                disabled={busy || signingOut}
                onClick={() => {
                  setShowStats(!statsOpen);
                  if (statsOpen) statsNavigation.current?.focus();
                }}
              >
                {statsOpen ? "Back to lobby" : "Player Stats"}
              </button>
            </nav>
          )}
          {!table && (
            <button type="button" onClick={signOut} disabled={busy || signingOut}>
              Sign out
            </button>
          )}
        </div>
      </header>
      {sessionError && (
        <p className="error" role="alert">
          {sessionError}
        </p>
      )}
      {table ? (
        <LiveTable
          subscription={{ room: table, playerId: identity.playerId, csrfToken, onLeft: left }}
          summary={summary}
          back={lobby}
        />
      ) : statsOpen ? (
        <PlayerStats />
      ) : (
        <LobbyView
          rooms={rooms}
          loading={loading}
          busy={busy || signingOut}
          error={issue}
          notice={notice}
          refresh={refresh}
          headingRef={headingRef}
          create={(settings, access) => void admit({ mode: "create", settings, access })}
          join={(code, password) => void admit({ mode: "join", code, password })}
        />
      )}
    </main>
  );
}

function LiveTable({
  subscription,
  summary,
  back,
}: {
  readonly subscription: Parameters<typeof useTableSocket>[0];
  readonly summary: RoomSummary | undefined;
  readonly back: () => void;
}) {
  const table = useTableSocket(subscription);
  const { state, leaving, issue, leave, reconnect } = table;
  switch (state.kind) {
    case "open": {
      const { revision, handId, turn } = state.snapshot;
      return (
        <TableView
          snapshot={state.snapshot}
          code={state.snapshot.access.code}
          leaving={leaving}
          issue={issue}
          leave={leave}
          hand={{
            busy: leaving || table.savingSettings || table.playingCommand,
            issue: table.gameIssue,
            start: table.startHand,
            retry: table.retrySettlement,
            skip: table.skipResult,
            act: (action) => {
              if (handId !== null && turn !== null) {
                table.act(action, { revision, handId, turnId: turn.turnId });
              }
            },
          }}
          settingsChange={{
            saving: table.savingSettings,
            saved: table.settingsSaved,
            issue: table.settingsIssue,
            save: table.saveSettings,
          }}
        />
      );
    }
    case "connecting":
      return (
        <div className="poker-title">
          <h1>{summary?.name ?? "Poker table"}</h1>
          <p role="status">Connecting to the table…</p>
        </div>
      );
    case "offline":
      return (
        <div className="poker-title">
          <h1>{summary?.name ?? "Poker table"}</h1>
          <p className="error" role="alert">
            {state.message}
          </p>
          <div className="poker-share">
            <button className="primary" type="button" onClick={reconnect}>
              Reconnect
            </button>
            <button type="button" onClick={back}>
              Back to lobby
            </button>
          </div>
        </div>
      );
  }
}
