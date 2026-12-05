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
  pay(payment: Payment, solver: Pick<ChangeTable, "denominations" | "cap" | "counts">): Inventory {
    if (solver.denominations.key !== this.denominations.key) throw new ChipError("SolverMismatch");
    switch (payment.type) {
      case "automatic":
        return this.payAutomatic(payment.debit, solver);
      case "manual": {
        if (
          payment.counts.length !== this.counts.length ||
          payment.counts.some((count, index) => parseCount(count) > at(this.counts, index))
        )
          throw new ChipError("Selection");
        const selected = Inventory.create(this.denominations, payment.counts, this.cap);
        const returned = selected.payAutomatic(payment.debit, solver);
        const remaining = this.counts.map((owned, index) =>
          parseCount(owned - at(payment.counts, index) + at(returned.counts, index)),
        );
        return Inventory.create(this.denominations, remaining, this.cap);
      }
      default:
        return assertNever(payment);
    }
  }

  private payAutomatic(debit: Amount, solver: Pick<ChangeTable, "cap" | "counts">): Inventory {
    if (debit > this.value) throw new ChipError("InsufficientValue");
    checkCap(checkedAmount(this.value - debit), solver.cap);
    if (debit === 0n) return this;
    if (debit === this.value) {
      return Inventory.create(
        this.denominations,
        this.counts.map(() => 0),
        this.cap,
      );
    }
    if (debit <= solver.cap) {
      const exact = solver.counts(debit);
      if (exact.every((spent, index) => spent <= at(this.counts, index))) {
        const counts = this.counts.map((owned, index) => owned - at(exact, index));
        return Inventory.create(this.denominations, counts, this.cap);
      }
    }

    const values = this.denominations.values;
    const counts = [...this.counts];
    let remaining: bigint = debit;
    for (let index = counts.length - 1; index >= 0; index--) {
      const coin = at(values, index);
      const owned = at(counts, index);
      const spent = remaining / coin < BigInt(owned) ? countFromBigInt(remaining / coin) : owned;
      counts[index] = owned - spent;
      remaining -= BigInt(spent) * coin;
    }
    if (remaining === 0n) return Inventory.create(this.denominations, counts, this.cap);
    const exact = this.selectSubset(debit);
    if (exact !== null) {
      return Inventory.create(
        this.denominations,
        this.counts.map((owned, index) => owned - at(exact, index)),
        this.cap,
      );
    }
    const index = values.findIndex(
      (coin, position) => coin > remaining && at(counts, position) > 0,
    );
    counts[index] = at(counts, index) - 1;
    const change = solver.counts(checkedAmount(at(values, index) - remaining));
    return Inventory.create(
      this.denominations,
      counts.map((owned, position) => parseCount(owned + at(change, position))),
      this.cap,
    );
  }

  private selectSubset(debit: Amount): readonly number[] | null {
    // Inventory value bounds the target to the room cap (at most 1,000,000).
    const target = Number(debit);
    const available = new Int32Array(target + 1).fill(-1);
    const predecessor = new Int8Array(target + 1).fill(-1);
    available[0] = 0;
    for (let index = 0; index < this.counts.length; index++) {
      const value = at(this.denominations.values, index);
      const count = at(this.counts, index);
      if (value > debit || count === 0) continue;
      const coin = Number(value);
      for (let amount = 0; amount <= target; amount++) {
        if (at(available, amount) >= 0) available[amount] = count;
        else if (amount >= coin && at(available, amount - coin) > 0) {
          predecessor[amount] = index;
          available[amount] = at(available, amount - coin) - 1;
        } else available[amount] = -1;
      }
      if (at(available, target) >= 0) {
        const selected = this.counts.map(() => 0);
        let remaining = target;
        while (remaining !== 0) {
          const index = at(predecessor, remaining);
          selected[index] = at(selected, index) + 1;
          remaining -= Number(at(this.denominations.values, index));
        }
        return selected;
      }
    }
    return null;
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
        const initialSolver = ChangeTable.automatic(buyIn, this.cap);
        const denominations = Denominations.automatic(this.bounds.maximum);
        let remaining = buyIn;
        const reserved = initialSolver.denominations.values.map((value) => {
          const reserve = value === 1n ? 20n : value <= this.bounds.bigBlind ? 10n : 0n;
          const count = remaining / value < reserve ? remaining / value : reserve;
          remaining = checkedAmount(remaining - value * count);
          return countFromBigInt(count);
        });
        const extra = initialSolver.counts(remaining);
        return Inventory.create(
          denominations,
          denominations.values.map((_, index) =>
            index < reserved.length ? parseCount(at(reserved, index) + at(extra, index)) : 0,
          ),
          this.cap,
        );
      }
      default:
        return assertNever(this.distribution);
    }
  }
}
