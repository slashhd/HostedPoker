import type {
  ChipMode,
  RoomAccessUpdate,
  RoomSettings,
  TurnTimer,
} from "../types/generated/protocol";
import { parseRoomSettings } from "../types/protocol";
import { circulatingCap } from "../utils/change";
import { type BuyInBounds, ChipConfig } from "../utils/chips";
import {
  ChipError,
  checkedAmount,
  countFromBigInt,
  MAX_CIRCULATING,
  parseMoney,
} from "../utils/money";

const cap = circulatingCap(checkedAmount(MAX_CIRCULATING));

export const timerPresets = {
  seconds15: "15 seconds",
  seconds30: "30 seconds",
  seconds60: "60 seconds",
} as const;
export const customTimerRange = { min: 1, max: 600 } as const;

export type SubmitRoomSettings = (settings: RoomSettings, access: RoomAccessUpdate) => void;

export type ChipDraft = {
  readonly id: number;
  readonly denomination: string;
  readonly count: string;
};

export function customTemplate(rows: readonly ChipDraft[]) {
  const template = rows.map((row) => ({
    value: parseMoney(row.denomination),
    count: countFromBigInt(parseMoney(row.count)),
  }));
  const total = checkedAmount(
    template.reduce((sum, chip) => sum + chip.value * BigInt(chip.count), 0n),
  );
  return { template, total };
}

export function readSettings(
  data: FormData,
  chips: { readonly mode: ChipMode["type"]; readonly rows: readonly ChipDraft[] },
) {
  const field = (key: string) => {
    const value = data.get(key);
    return typeof value === "string" ? value.trim() : "";
  };
  const name = field("name");
  if (!name || [...name].length > 64 || name.includes("\0"))
    throw new SettingsInputError("Enter a table name of 1 to 64 characters.");
  const smallBlind = parseMoney(field("smallBlind"));
  const bigBlind = parseMoney(field("bigBlind"));
  const custom = chips.mode === "custom" ? customTemplate(chips.rows) : undefined;
  const starting = custom?.total ?? parseMoney(field("starting"));
  const bounds: BuyInBounds = {
    smallBlind,
    bigBlind,
    starting,
    minimum: custom?.total ?? parseMoney(field("minimum")),
    maximum: custom?.total ?? parseMoney(field("maximum")),
  };
  if (custom) ChipConfig.custom(bounds, custom.template, cap);
  else ChipConfig.automatic(bounds, cap);
  return parseRoomSettings({
    name,
    seats: Number(field("seats")),
    smallBlind: smallBlind.toString(),
    bigBlind: bigBlind.toString(),
    startingStack: starting.toString(),
    minBuyIn: bounds.minimum.toString(),
    maxBuyIn: bounds.maximum.toString(),
    timer: readTimer(data),
    chipMode: custom
      ? {
          type: "custom",
          startingInventory: custom.template.map((chip) => ({
            denomination: chip.value.toString(),
            count: chip.count,
          })),
        }
      : { type: chips.mode },
    visualsEnabled: chips.mode !== "numeric" && data.has("visuals"),
  });
}

function readTimer(data: FormData): TurnTimer {
  const type = data.get("timer");
  switch (type) {
    case "seconds15":
    case "seconds30":
    case "seconds60":
      return { type };
    case "custom": {
      const value = data.get("seconds");
      const seconds = typeof value === "string" ? Number(value) : NaN;
      const { min, max } = customTimerRange;
      if (Number.isInteger(seconds) && seconds >= min && seconds <= max) return { type, seconds };
      throw new SettingsInputError(`Enter a whole number from ${min} to ${max} seconds.`);
    }
    default:
      throw new SettingsInputError("Choose a turn timer.");
  }
}

export function readAccess(data: FormData): RoomAccessUpdate {
  const hidden = data.has("hidden");
  const action = data.get("passwordAction");
  const value = data.get("password");
  if (action === "remove") return { hidden, password: { type: "remove" } };
  if (action === "keep" || (action === null && (value === null || value === ""))) {
    return { hidden, password: { type: "keep" } };
  }
  if (typeof value === "string" && (action === "set" || action === null)) {
    const length = [...value].length;
    if (length >= 8 && length <= 128 && !value.includes("\0")) {
      return { hidden, password: { type: "set", value } };
    }
  }
  throw new SettingsInputError("Enter a table password of 8 to 128 characters.");
}

class SettingsInputError extends Error {
  readonly name = "SettingsInputError";
}

export function settingsError(error: unknown): string {
  if (error instanceof SettingsInputError) return error.message;
  if (!(error instanceof ChipError)) throw error;
  switch (error.code) {
    case "Settings":
      return "Use 0 < small blind < big blind ≤ minimum buy-in ≤ starting stack ≤ maximum buy-in (up to 100,000).";
    case "Denominations":
      return "Use 1 to 8 different positive chip values, including a chip worth 1.";
    case "Money":
    case "CountOverflow":
      return "Enter whole chip amounts and counts using digits only, without leading zeroes.";
    case "CirculatingLimit":
    case "Template":
      return "The custom chip total must be a valid starting stack, up to 100,000.";
    default:
      return "Check the chip configuration and try again.";
  }
}
