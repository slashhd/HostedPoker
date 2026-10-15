import { ChangeTable, type CirculatingCap, checkCap, Denominations } from "./change";
import {
  type Amount,
  assertNever,
  at,
  ChipError,
  checkedAmount,
  countFromBigInt,
  MAX_BUY_IN,
  parseCount,
} from "./money";

export type Payment =
  | { readonly type: "automatic"; readonly debit: Amount }
  | { readonly type: "manual"; readonly debit: Amount; readonly counts: readonly number[] };
export type BuyInBounds = {
  readonly smallBlind: Amount;
  readonly bigBlind: Amount;
  readonly minimum: Amount;
  readonly starting: Amount;
  readonly maximum: Amount;
};

export class Inventory {
  readonly value: Amount;
  private constructor(
    readonly denominations: Denominations,
    readonly counts: readonly number[],
    readonly cap: CirculatingCap,
  ) {
    if (counts.length !== denominations.values.length) throw new ChipError("Template");
    const value = counts.reduce(
      (sum, count, index) =>
        checkedAmount(sum + at(denominations.values, index) * BigInt(parseCount(count))),
      checkedAmount(0n),
    );
    checkCap(value, cap);
    this.value = value;
    this.counts = Object.freeze([...counts]);
  }
  static create(
    denominations: Denominations,
    counts: readonly number[],
    cap: CirculatingCap,
  ): Inventory {
    return new Inventory(denominations, counts, cap);
  }
  pay(payment: Payment, solver: Pick<ChangeTable, "denominations" | "counts">): Inventory {
    if (solver.denominations.key !== this.denominations.key) throw new ChipError("SolverMismatch");
    switch (payment.type) {
      case "automatic": {
        if (payment.debit > this.value) throw new ChipError("InsufficientValue");
        return Inventory.create(
          this.denominations,
          solver.counts(checkedAmount(this.value - payment.debit)),
          this.cap,
        );
      }
      case "manual": {
        if (
          payment.counts.length !== this.counts.length ||
          payment.counts.some((count, index) => parseCount(count) > at(this.counts, index))
        )
          throw new ChipError("Selection");
        const selected = Inventory.create(this.denominations, payment.counts, this.cap);
        if (selected.value < payment.debit) throw new ChipError("InsufficientValue");
        const change = solver.counts(checkedAmount(selected.value - payment.debit));
        const remaining = this.counts.map((owned, index) =>
          parseCount(owned - at(payment.counts, index) + at(change, index)),
        );
        return Inventory.create(this.denominations, remaining, this.cap);
      }
      default:
        return assertNever(payment);
    }
  }
}

export function payNumeric(stack: Amount, payment: Payment, cap: CirculatingCap): Amount {
  checkCap(stack, cap);
  switch (payment.type) {
    case "manual":
      throw new ChipError("NumericSelection");
    case "automatic":
      if (payment.debit > stack) throw new ChipError("InsufficientValue");
      return checkedAmount(stack - payment.debit);
    default:
      return assertNever(payment);
  }
}

type Distribution =
  | { readonly type: "automatic" }
  | { readonly type: "custom"; readonly inventory: Inventory };
export class ChipConfig {
  private constructor(
    readonly bounds: BuyInBounds,
    readonly cap: CirculatingCap,
    private readonly distribution: Distribution,
  ) {}
  private static validate(bounds: BuyInBounds, cap: CirculatingCap): void {
    if (
      bounds.smallBlind === 0n ||
      bounds.smallBlind >= bounds.bigBlind ||
      bounds.bigBlind > bounds.minimum ||
      bounds.minimum > bounds.starting ||
      bounds.starting > bounds.maximum ||
      bounds.maximum > MAX_BUY_IN
    )
      throw new ChipError("Settings");
    checkCap(bounds.maximum, cap);
  }
  static automatic(bounds: BuyInBounds, cap: CirculatingCap): ChipConfig {
    ChipConfig.validate(bounds, cap);
    return new ChipConfig(Object.freeze({ ...bounds }), cap, { type: "automatic" });
  }
  static custom(
    bounds: BuyInBounds,
    template: readonly { readonly value: Amount; readonly count: number }[],
    cap: CirculatingCap,
  ): ChipConfig {
    const fixed = Object.freeze({ ...bounds, minimum: bounds.starting, maximum: bounds.starting });
    ChipConfig.validate(fixed, cap);
    if (template.length > 8) throw new ChipError("Denominations");
    const denominations = Denominations.custom(template.map((pair) => pair.value));
    const sorted = [...template].sort((left, right) =>
      left.value < right.value ? -1 : left.value > right.value ? 1 : 0,
    );
    const inventory = Inventory.create(
      denominations,
      sorted.map((pair) => pair.count),
      cap,
    );
    if (inventory.value !== fixed.starting) throw new ChipError("Template");
    return new ChipConfig(fixed, cap, { type: "custom", inventory });
  }
  validateAdmission(buyIn: Amount, circulating: Amount): void {
    if (buyIn < this.bounds.minimum || buyIn > this.bounds.maximum) throw new ChipError("BuyIn");
    checkCap(checkedAmount(circulating + buyIn), this.cap);
  }
  admit(buyIn: Amount, circulating: Amount): Inventory {
    this.validateAdmission(buyIn, circulating);
    switch (this.distribution.type) {
      case "custom":
        return this.distribution.inventory;
      case "automatic": {
        const solver = ChangeTable.automatic(buyIn, this.cap);
        let remaining = buyIn;
        const reserved = solver.denominations.values.map((value) => {
          const reserve = value === 1n ? 20n : value <= this.bounds.bigBlind ? 10n : 0n;
          const count = remaining / value < reserve ? remaining / value : reserve;
          remaining = checkedAmount(remaining - value * count);
          return countFromBigInt(count);
        });
        const extra = solver.counts(remaining);
        return Inventory.create(
          solver.denominations,
          reserved.map((count, index) => parseCount(count + at(extra, index))),
          this.cap,
        );
      }
      default:
        return assertNever(this.distribution);
    }
  }
}
