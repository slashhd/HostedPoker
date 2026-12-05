import type { Ref, SubmitEvent } from "react";
import type { RoomSummary } from "../types/generated/protocol";
import { RoomSettingsForm } from "./room-settings-form";
import type { SubmitRoomSettings } from "./settings-draft";

type Props = {
  readonly rooms: readonly RoomSummary[] | undefined;
  readonly loading: boolean;
  readonly busy: boolean;
  readonly error: string | undefined;
  readonly notice: string | undefined;
  readonly headingRef: Ref<HTMLHeadingElement>;
  readonly refresh: () => void;
  readonly create: SubmitRoomSettings;
  readonly join: (code: string, password: string | null) => void;
};

export function LobbyView({
  rooms,
  loading,
  busy,
  error,
  notice,
  headingRef,
  refresh,
  create,
  join,
}: Props) {
  function joinTable(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const code = data.get("code");
    const password = data.get("password");
    if (typeof code === "string" && typeof password === "string") {
      join(code.trim().toUpperCase(), password || null);
    }
  }

  return (
    <>
      <div className="poker-title">
        <h1 ref={headingRef} tabIndex={-1}>
          Poker lobby
        </h1>
        <p className="poker-muted">Set up a table or join one with a table code.</p>
      </div>
      {notice && <p role="status">{notice}</p>}
      <div className="poker-lobby">
        <section className="poker-room-list" aria-labelledby="table-list-title" aria-busy={loading}>
          <div className="poker-bar">
            <h2 id="table-list-title">Available tables</h2>
            <button type="button" onClick={refresh} disabled={loading || busy}>
              Refresh
            </button>
          </div>
          {loading && <p role="status">Loading tables…</p>}
          {error && (
            <p role="alert" className="error">
              {error}
            </p>
          )}
          {!loading && rooms?.length === 0 && (
            <p className="poker-muted">No tables yet. Create one to invite another player.</p>
          )}
          {rooms && rooms.length > 0 && (
            <ul className="poker-rows">
              {rooms.map((room) => (
                <li className="poker-row" key={room.incarnationId}>
                  <div className="poker-bar">
                    <div>
                      <strong>{room.name}</strong>
                      <p className="poker-muted">
                        {room.occupiedSeats}/{room.settings.seats} seats ·{" "}
                        {room.settings.smallBlind}/{room.settings.bigBlind} blinds
                        {room.locked ? " · Password required" : ""}
                      </p>
                    </div>
                    {!room.locked && (
                      <button type="button" disabled={busy} onClick={() => join(room.code, null)}>
                        Join {room.name}
                      </button>
                    )}
                  </div>
                </li>
              ))}
            </ul>
          )}
        </section>
        <div className="poker-admission">
          <section aria-labelledby="create-table-title">
            <h2 id="create-table-title">Create a table</h2>
            <RoomSettingsForm busy={busy} submitLabel="Create table" onSubmit={create} />
          </section>
          <section aria-labelledby="join-table-title">
            <h2 id="join-table-title">Join by code</h2>
            <form onSubmit={joinTable}>
              <label htmlFor="table-code">Table code</label>
              <input
                id="table-code"
                name="code"
                required
                pattern="[A-Za-z0-9]{8}"
                autoCapitalize="characters"
                autoComplete="off"
                spellCheck={false}
                readOnly={busy}
              />
              <label htmlFor="table-password">Table password (optional)</label>
              <input
                id="table-password"
                name="password"
                type="password"
                autoComplete="off"
                readOnly={busy}
              />
              <button type="submit" disabled={busy}>
                Join table
              </button>
            </form>
          </section>
        </div>
      </div>
    </>
  );
}
