import { type SubmitEvent, useId, useRef, useState } from "react";
import type { ChipMode, RoomSettings, RoomSnapshot } from "../types/generated/protocol";
import { ChipError } from "../utils/money";
import {
  type ChipDraft,
  customTemplate,
  customTimerRange,
  readAccess,
  readSettings,
  type SubmitRoomSettings,
  settingsError,
  timerPresets,
} from "./settings-draft";
import "./table-settings.css";

type Props = {
  readonly initial?: RoomSettings;
  readonly initialAccess?: Pick<RoomSnapshot["access"], "hidden" | "locked">;
  readonly busy: boolean;
  readonly submitLabel: string;
  readonly onSubmit: SubmitRoomSettings;
};

const sizes = [2, 3, 4, 5, 6, 7, 8, 9, 10] as const;
const format = new Intl.NumberFormat("en");

export function RoomSettingsForm({ initial, initialAccess, busy, submitLabel, onSubmit }: Props) {
  const id = useId();
  const initialTimer = initial?.timer;
  const [customTimer, setCustomTimer] = useState(initialTimer?.type === "custom");
  const [replacePassword, setReplacePassword] = useState(false);
  const [mode, setMode] = useState<ChipMode["type"]>(initial?.chipMode.type ?? "automatic");
  const [visuals, setVisuals] = useState(
    initial?.chipMode.type === "numeric" || initial?.visualsEnabled !== false,
  );
  const [rows, setRows] = useState<readonly ChipDraft[]>(() =>
    initial?.chipMode.type === "custom"
      ? initial.chipMode.startingInventory.map((chip, index) => ({
          id: index,
          denomination: chip.denomination,
          count: String(chip.count),
        }))
      : [
          { id: 0, denomination: "1", count: "20" },
          { id: 1, denomination: "20", count: "99" },
        ],
  );
  const nextId = useRef(rows.length);
  const [error, setError] = useState<string>();

  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (busy) return;
    setError(undefined);
    try {
      const data = new FormData(event.currentTarget);
      onSubmit(readSettings(data, { mode, rows }), readAccess(data));
    } catch (cause) {
      setError(settingsError(cause));
    }
  }

  function updateChip(rowId: number, field: "denomination" | "count", value: string) {
    setRows((current) =>
      current.map((row) => (row.id === rowId ? { ...row, [field]: value } : row)),
    );
  }

  const moneyFields = [
    { name: "minimum", label: "Minimum buy-in", value: initial?.minBuyIn ?? "1000" },
    { name: "starting", label: "Starting stack", value: initial?.startingStack ?? "2000" },
    { name: "maximum", label: "Maximum buy-in", value: initial?.maxBuyIn ?? "10000" },
  ] as const;

  return (
    <form className="room-settings-form" onSubmit={submit} aria-busy={busy}>
      <fieldset disabled={busy}>
        <label htmlFor={`${id}-name`}>Table name</label>
        <input
          id={`${id}-name`}
          name="name"
          defaultValue={initial?.name}
          required
          maxLength={128}
        />
        <div className="room-settings-pair">
          <div>
            <label htmlFor={`${id}-seats`}>Seats</label>
            <select id={`${id}-seats`} name="seats" defaultValue={initial?.seats ?? 2}>
              {sizes.map((count) => (
                <option value={count} key={count}>
                  {count}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label htmlFor={`${id}-timer`}>Turn timer</label>
            <select
              id={`${id}-timer`}
              name="timer"
              defaultValue={initialTimer?.type ?? "seconds30"}
              onChange={(event) => setCustomTimer(event.currentTarget.value === "custom")}
            >
              {Object.entries(timerPresets).map(([type, label]) => (
                <option key={type} value={type}>
                  {label}
                </option>
              ))}
              <option value="custom">Custom</option>
            </select>
          </div>
          <div className="room-settings-seconds" hidden={!customTimer}>
            <label htmlFor={`${id}-seconds`}>Custom seconds (1–600)</label>
            <input
              id={`${id}-seconds`}
              name="seconds"
              type="number"
              inputMode="numeric"
              min={customTimerRange.min}
              max={customTimerRange.max}
              step={1}
              defaultValue={initialTimer?.type === "custom" ? initialTimer.seconds : 30}
              required
              disabled={!customTimer}
            />
          </div>
          <div>
            <label htmlFor={`${id}-small`}>Small blind</label>
            <input
              id={`${id}-small`}
              name="smallBlind"
              inputMode="numeric"
              defaultValue={initial?.smallBlind ?? "10"}
              required
              maxLength={6}
            />
          </div>
          <div>
            <label htmlFor={`${id}-big`}>Big blind</label>
            <input
              id={`${id}-big`}
              name="bigBlind"
              inputMode="numeric"
              defaultValue={initial?.bigBlind ?? "20"}
              required
              maxLength={6}
            />
          </div>
        </div>
        <label htmlFor={`${id}-mode`}>Chip mode</label>
        <select
          id={`${id}-mode`}
          value={mode}
          onChange={(event) => {
            const value = event.currentTarget.value;
            if (value === "numeric" || value === "automatic" || value === "custom") setMode(value);
          }}
        >
          <option value="automatic">Automatic chips</option>
          <option value="custom">Custom chips</option>
          <option value="numeric">Numbers only</option>
        </select>
        <div hidden={mode === "custom"}>
          {moneyFields.map(({ name, label, value }) => (
            <div key={name}>
              <label htmlFor={`${id}-${name}`}>{label}</label>
              <input
                id={`${id}-${name}`}
                name={name}
                inputMode="numeric"
                defaultValue={value}
                required
                disabled={mode === "custom"}
                maxLength={6}
              />
            </div>
          ))}
        </div>
        {mode === "custom" && (
          <div className="room-settings-custom">
            <p className="poker-muted">
              The chip total is the fixed buy-in. Include a chip worth 1, even if its count is zero.
            </p>
            {rows.map((row, index) => (
              <div className="room-settings-chip-row" key={row.id}>
                <div className="room-settings-pair">
                  <div>
                    <label htmlFor={`${id}-denom-${row.id}`}>Chip value {index + 1}</label>
                    <input
                      id={`${id}-denom-${row.id}`}
                      inputMode="numeric"
                      value={row.denomination}
                      onChange={(event) =>
                        updateChip(row.id, "denomination", event.currentTarget.value)
                      }
                      maxLength={19}
                      required
                    />
                  </div>
                  <div>
                    <label htmlFor={`${id}-count-${row.id}`}>Count {index + 1}</label>
                    <input
                      id={`${id}-count-${row.id}`}
                      inputMode="numeric"
                      value={row.count}
                      onChange={(event) => updateChip(row.id, "count", event.currentTarget.value)}
                      maxLength={10}
                      required
                    />
                  </div>
                </div>
                {rows.length > 1 && (
                  <button
                    type="button"
                    onClick={() =>
                      setRows((current) => current.filter((chip) => chip.id !== row.id))
                    }
                  >
                    Remove chip {index + 1}
                  </button>
                )}
              </div>
            ))}
            <p>
              <output aria-label="Fixed buy-in">{fixedTotal(rows)} chips</output> fixed buy-in
            </p>
            <button
              type="button"
              disabled={rows.length >= 8}
              onClick={() => {
                const rowId = nextId.current;
                nextId.current += 1;
                setRows((current) => [...current, { id: rowId, denomination: "", count: "0" }]);
              }}
            >
              Add denomination
            </button>
          </div>
        )}
        {mode !== "numeric" && (
          <label className="room-settings-check">
            <input
              type="checkbox"
              name="visuals"
              checked={visuals}
              onChange={(event) => setVisuals(event.currentTarget.checked)}
            />
            Show chip stacks
          </label>
        )}
        <div className="room-settings-access">
          <label className="room-settings-check">
            <input type="checkbox" name="hidden" defaultChecked={initialAccess?.hidden ?? false} />
            Hide from lobby
          </label>
          {initialAccess?.locked && (
            <>
              <label htmlFor={`${id}-password-action`}>Table password</label>
              <select
                id={`${id}-password-action`}
                name="passwordAction"
                defaultValue="keep"
                onChange={(event) => setReplacePassword(event.currentTarget.value === "set")}
              >
                <option value="keep">Keep current password</option>
                <option value="set">Set new password</option>
                <option value="remove">Remove password</option>
              </select>
            </>
          )}
          {(!initialAccess?.locked || replacePassword) && (
            <>
              <label htmlFor={`${id}-password`}>
                {replacePassword ? "New table password" : "Table password (optional)"}
              </label>
              <input
                id={`${id}-password`}
                name="password"
                type="password"
                autoComplete="new-password"
                aria-describedby={`${id}-password-hint`}
                required={replacePassword}
              />
              <p id={`${id}-password-hint`} className="hint">
                Use 8–128 characters.
              </p>
            </>
          )}
        </div>
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        <button className="primary" type="submit">
          {submitLabel}
        </button>
      </fieldset>
    </form>
  );
}

function fixedTotal(rows: readonly ChipDraft[]): string {
  try {
    return format.format(customTemplate(rows).total);
  } catch (error) {
    if (!(error instanceof ChipError)) throw error;
    return "—";
  }
}
