import { z } from "zod";
import { type CirculatingCap, circulatingCap, Denominations } from "./change";
import type { Payment } from "./chips";
import { type Amount, assertNever, ChipError, errorCode, MAX_COUNT, parseMoney } from "./money";

const text = z.string().max(19);
const counts = z.array(z.number().int().min(0).max(MAX_COUNT)).max(8).readonly();
const solver = z.discriminatedUnion("type", [
  z.strictObject({ type: z.literal("custom"), values: z.array(text).min(1).max(8).readonly() }),
  z.strictObject({ type: z.literal("automatic"), target: text }),
]);
const payment = z.discriminatedUnion("type", [
  z.strictObject({ type: z.literal("automatic"), debit: text }),
  z.strictObject({ type: z.literal("manual"), debit: text, counts }),
]);
const id = z.number().int().min(1).max(Number.MAX_SAFE_INTEGER);
export const requestSchema = z.discriminatedUnion("type", [
  z.strictObject({ type: z.literal("change"), id, cap: text, solver, amount: text }),
  z.strictObject({ type: z.literal("physical"), id, cap: text, solver, counts, payment }),
  z.strictObject({ type: z.literal("numeric"), id, cap: text, stack: text, payment }),
]);
export type WireRequest = z.infer<typeof requestSchema>;
type WithoutId<T> = T extends { readonly id: number } ? Omit<T, "id"> : never;
export type PreviewInput = WithoutId<WireRequest>;
export const replySchema = z.discriminatedUnion("type", [
  z.strictObject({
    type: z.literal("preview"),
    id,
    counts: counts.nullable(),
    value: text,
    stats: z.strictObject({
      entries: z.number().int().min(0).max(8),
      builds: z.number().int().min(0).max(Number.MAX_SAFE_INTEGER),
      bytes: z.number().int().min(0).max(32000032),
    }),
  }),
  z.strictObject({
    type: z.literal("error"),
    id: z.number().int().min(0).max(Number.MAX_SAFE_INTEGER),
    code: errorCode,
  }),
]);
export type WireReply = z.infer<typeof replySchema>;
export type PreviewResult = {
  readonly counts: readonly number[] | null;
  readonly value: Amount;
  readonly stats: { readonly entries: number; readonly builds: number; readonly bytes: number };
};
type Solver =
  | { readonly type: "custom"; readonly denominations: Denominations }
  | { readonly type: "automatic"; readonly target: Amount; readonly denominations: Denominations };
type Common = { readonly id: number; readonly cap: CirculatingCap };
export type PreviewRequest = Common &
  (
    | { readonly type: "change"; readonly solver: Solver; readonly amount: Amount }
    | {
        readonly type: "physical";
        readonly solver: Solver;
        readonly counts: readonly number[];
        readonly payment: Payment;
      }
    | { readonly type: "numeric"; readonly stack: Amount; readonly payment: Payment }
  );

function parseSolver(value: z.infer<typeof solver>): Solver {
  switch (value.type) {
    case "custom":
      return { type: "custom", denominations: Denominations.custom(value.values.map(parseMoney)) };
    case "automatic": {
      const target = parseMoney(value.target);
      return { type: "automatic", target, denominations: Denominations.automatic(target) };
    }
    default:
      return assertNever(value);
  }
}
function parsePayment(value: z.infer<typeof payment>): Payment {
  switch (value.type) {
    case "automatic":
      return { type: "automatic", debit: parseMoney(value.debit) };
    case "manual":
      return { type: "manual", debit: parseMoney(value.debit), counts: value.counts };
    default:
      return assertNever(value);
  }
}
export function parsePreviewRequest(value: unknown): PreviewRequest {
  const parsed = requestSchema.safeParse(value);
  if (!parsed.success) throw new ChipError("InvalidMessage");
  const request = parsed.data;
  const common = { id: request.id, cap: circulatingCap(parseMoney(request.cap)) };
  switch (request.type) {
    case "change":
      return {
        ...common,
        type: "change",
        solver: parseSolver(request.solver),
        amount: parseMoney(request.amount),
      };
    case "physical":
      return {
        ...common,
        type: "physical",
        solver: parseSolver(request.solver),
        counts: request.counts,
        payment: parsePayment(request.payment),
      };
    case "numeric":
      return {
        ...common,
        type: "numeric",
        stack: parseMoney(request.stack),
        payment: parsePayment(request.payment),
      };
    default:
      return assertNever(request);
  }
}

export function parsePreviewReply(value: unknown): WireReply {
  const parsed = replySchema.safeParse(value);
  if (!parsed.success) throw new ChipError("InvalidMessage");
  switch (parsed.data.type) {
    case "preview":
      parseMoney(parsed.data.value);
      return parsed.data;
    case "error":
      return parsed.data;
    default:
      return assertNever(parsed.data);
  }
}
