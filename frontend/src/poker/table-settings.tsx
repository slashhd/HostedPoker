import { useEffect, useState } from "react";
import type { RoomSnapshot } from "../types/generated/protocol";
import { RoomSettingsForm } from "./room-settings-form";
import { type SubmitRoomSettings, timerPresets } from "./settings-draft";

const modes = { numeric: "Numbers only", automatic: "Automatic chips", custom: "Custom chips" };
const amountFormat = new Intl.NumberFormat("en");

type Props = {
  readonly snapshot: RoomSnapshot;
  readonly leaving: boolean;
  readonly saving: boolean;
  readonly saved: boolean;
  readonly issue: string | undefined;
  readonly save: SubmitRoomSettings;
};

export function TableSettings({ snapshot, leaving, saving, saved, issue, save }: Props) {
  const [editing, setEditing] = useState(false);
  const { access, settings } = snapshot;
  const { timer } = settings;
  const admin = snapshot.adminId === snapshot.recipient.playerId;
  const canEdit =
    admin &&
    snapshot.seats.length === 1 &&
    snapshot.phase.type === "waiting" &&
    snapshot.handId === null;

  useEffect(() => {
    if (saved || !canEdit) setEditing(false);
  }, [saved, canEdit]);

  return (
    <section className="poker-room-list table-settings" aria-labelledby="table-settings-heading">
      <div className="poker-bar">
        <h2 id="table-settings-heading">Table settings</h2>
        {canEdit && !editing && (
          <button type="button" onClick={() => setEditing(true)} disabled={leaving}>
            Edit settings
          </button>
        )}
      </div>
      <dl className="table-settings-values">
        <div>
          <dt>Seats</dt>
          <dd>{settings.seats}</dd>
        </div>
        <div>
          <dt>Blinds</dt>
          <dd>
            {settings.smallBlind} / {settings.bigBlind}
          </dd>
        </div>
        <div>
          <dt>Turn timer</dt>
          <dd>
            {timer.type === "custom"
              ? `${timer.seconds} ${timer.seconds === 1 ? "second" : "seconds"}`
              : timerPresets[timer.type]}
          </dd>
        </div>
        <div>
          <dt>Starting stack</dt>
          <dd>{amountFormat.format(BigInt(settings.startingStack))}</dd>
        </div>
        <div>
          <dt>Buy-in range</dt>
          <dd>
            {amountFormat.format(BigInt(settings.minBuyIn))} –{" "}
            {amountFormat.format(BigInt(settings.maxBuyIn))}
          </dd>
        </div>
        <div>
          <dt>Chip mode</dt>
          <dd>
            {modes[settings.chipMode.type]}
            {settings.chipMode.type !== "numeric" && !settings.visualsEnabled
              ? " · stacks hidden"
              : ""}
          </dd>
        </div>
        <div>
          <dt>Lobby visibility</dt>
          <dd>{access.hidden ? "Hidden" : "Listed"}</dd>
        </div>
        <div>
          <dt>Access</dt>
          <dd>{access.locked ? "Password required" : "No password required"}</dd>
        </div>
      </dl>
      {admin && !canEdit && (
        <p className="poker-muted">
          You can edit settings before the first hand, while you are the only seated player.
        </p>
      )}
      {issue && (
        <p role="alert" className="error">
          {issue}
        </p>
      )}
      {editing && canEdit && (
        <div className="table-settings-editor">
          <RoomSettingsForm
            initial={settings}
            initialAccess={access}
            busy={saving || leaving}
            submitLabel="Save settings"
            onSubmit={save}
          />
          <button type="button" disabled={saving} onClick={() => setEditing(false)}>
            Cancel
          </button>
        </div>
      )}
      {saving && <p role="status">Saving settings…</p>}
    </section>
  );
}
