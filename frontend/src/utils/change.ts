import { z } from "zod";
import {
  type Amount,
  at,
  ChipError,
  checkedAmount,
  countFromBigInt,
  MAX_BUY_IN,
  MAX_CIRCULATING,
} from "./money";

const capSchema = z.bigint().min(1n).max(MAX_CIRCULATING).brand("CirculatingCap");
export type CirculatingCap = z.infer<typeof capSchema>;
export function circulatingCap(value: Amount): CirculatingCap {
  const parsed = capSchema.safeParse(value);
  if (!parsed.success) throw new ChipError("CirculatingLimit");
  return parsed.data;
}
export function checkCap(value: Amount, cap: CirculatingCap): void {
  if (value > cap) throw new ChipError("CirculatingLimit");
}

export class Denominations {
  private constructor(readonly values: readonly Amount[]) {}
  static custom(values: readonly Amount[]): Denominations {
    if (values.length === 0 || values.length > 8) throw new ChipError("Denominations");
    const sorted = [...values].sort((left, right) => (left < right ? -1 : left > right ? 1 : 0));
    if (sorted[0] !== 1n || sorted.some((value, index) => index > 0 && value === sorted[index - 1]))
      throw new ChipError("Denominations");
    return new Denominations(Object.freeze(sorted));
  }
  static automatic(target: Amount): Denominations {
    if (target === 0n || target > MAX_BUY_IN) throw new ChipError("BuyIn");
    const cutoff = target / 4n > 1n ? target / 4n : 1n;
    return new Denominations(
      Object.freeze(
        [1n, 5n, 25n, 100n, 500n, 1000n, 5000n, 25000n]
          .filter((value) => value <= cutoff)
          .map(checkedAmount),
      ),
    );
  }
  get key(): string {
    return this.values.join(",");
  }
}

export class ChangeTable {
  private constructor(
    readonly denominations: Denominations,
    readonly cap: CirculatingCap,
    private readonly minimum: Uint32Array | null,
  ) {}
  static automatic(target: Amount, cap: CirculatingCap): ChangeTable {
    return new ChangeTable(Denominations.automatic(target), cap, null);
  }
  static custom(denominations: Denominations, cap: CirculatingCap): ChangeTable {
    const limit = Number(cap);
    const coins = denominations.values.filter((value) => value <= cap).map(Number);
    const minimum = new Uint32Array(limit + 1);
    for (let amount = 1; amount <= limit; amount++) {
      let best = amount;
      for (const coin of coins) {
        if (coin > amount) break;
        best = Math.min(best, at(minimum, amount - coin) + 1);
      }
      minimum[amount] = best;
    }
    return new ChangeTable(denominations, cap, minimum);
  }
  get storageBytes(): number {
    return this.minimum?.byteLength ?? 0;
  }
  counts(amount: Amount): readonly number[] {
    checkCap(amount, this.cap);
    const counts = this.denominations.values.map(() => 0);
    let remaining = amount;
    for (let index = counts.length - 1; index >= 0; index--) {
      const coin = at(this.denominations.values, index);
      if (this.minimum === null) {
        counts[index] = countFromBigInt(remaining / coin);
        remaining = checkedAmount(remaining % coin);
      } else {
        while (
          coin <= remaining &&
          at(this.minimum, Number(remaining - coin)) + 1 === at(this.minimum, Number(remaining))
        ) {
          counts[index] = at(counts, index) + 1;
          remaining = checkedAmount(remaining - coin);
        }
      }
    }
    if (remaining !== 0n) throw new ChipError("SolverInvariant");
    return Object.freeze(counts);
  }
}

export class SolverCache {
  private readonly tables = new Map<string, ChangeTable>();
  private builds = 0;
  get stats(): { readonly entries: number; readonly builds: number; readonly bytes: number } {
    return {
      entries: this.tables.size,
      builds: this.builds,
      bytes: [...this.tables.values()].reduce((sum, table) => sum + table.storageBytes, 0),
    };
  }
  withTable<T>(
    denominations: Denominations,
    cap: CirculatingCap,
    consume: (table: ChangeTable) => T,
  ): T {
    const key = `${cap}:${denominations.key}`;
    let table = this.tables.get(key);
    if (table === undefined) {
      if (this.tables.size === 8) {
        const oldest = this.tables.keys().next();
        if (!oldest.done) this.tables.delete(oldest.value);
      }
      table = ChangeTable.custom(denominations, cap);
      this.tables.set(key, table);
      this.builds++;
    }
    return consume(table);
  }
}
