import Ajv from "ajv";
import { z } from "zod";
import type { ChipAmount as WireAmount } from "../types/generated/protocol";
import serverSchema from "../types/generated/server.schema.json";

export const MAX_AMOUNT = 9223372036854775807n;
export const MAX_BUY_IN = 100000n;
export const MAX_CIRCULATING = 1000000n;
export const MAX_COUNT = 4294967295;

export const errorCode = z.enum([
  "Money",
  "Denominations",
  "CirculatingLimit",
  "BuyIn",
  "Settings",
  "Template",
  "CountOverflow",
  "Selection",
  "InsufficientValue",
  "NumericSelection",
  "SolverMismatch",
  "SolverInvariant",
  "InvalidMessage",
  "Superseded",
  "Closed",
  "WorkerFailure",
]);
export type ChipErrorCode = z.infer<typeof errorCode>;
export class ChipError extends Error {
  readonly name = "ChipError";
  constructor(readonly code: ChipErrorCode) {
    super(code);
  }
}

const amount = z.bigint().min(0n).max(MAX_AMOUNT).brand("Amount");
export type Amount = z.infer<typeof amount>;
const validateWire = new Ajv({ strict: true }).compile<WireAmount>(
  serverSchema.definitions.ChipAmount,
);

export function checkedAmount(value: bigint): Amount {
  const parsed = amount.safeParse(value);
  if (!parsed.success) throw new ChipError("Money");
  return parsed.data;
}
export function parseWireChipAmount(value: unknown): WireAmount | undefined {
  return validateWire(value) && BigInt(value) <= MAX_AMOUNT ? value : undefined;
}
export function parseMoney(value: unknown): Amount {
  const wire = parseWireChipAmount(value);
  if (wire === undefined) throw new ChipError("Money");
  return checkedAmount(BigInt(wire));
}
export function formatMoney(value: Amount): string {
  return value.toString();
}
export function addMoney(left: Amount, right: Amount): Amount {
  return checkedAmount(left + right);
}
export function subtractMoney(left: Amount, right: Amount): Amount {
  return checkedAmount(left - right);
}

export function parseCount(value: unknown): number {
  if (typeof value !== "number" || !Number.isInteger(value) || value < 0 || value > MAX_COUNT)
    throw new ChipError("CountOverflow");
  return value;
}
export function countFromBigInt(value: bigint): number {
  if (value < 0n || value > BigInt(MAX_COUNT)) throw new ChipError("CountOverflow");
  return Number(value);
}
export function at<T>(values: ArrayLike<T>, index: number): T {
  const value = values[index];
  if (value === undefined) throw new ChipError("SolverInvariant");
  return value;
}
export function assertNever(_value: never): never {
  throw new ChipError("SolverInvariant");
}
