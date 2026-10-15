import { expect, it } from "vitest";
import { ChangeTable, circulatingCap, Denominations } from "./change";
import { Inventory, payNumeric } from "./chips";
import { at, checkedAmount } from "./money";

function enumerate(coins: readonly number[], amount: number): readonly number[] {
  let best: readonly number[] = [];
  let minimum = Infinity;
  const counts = coins.map(() => 0);
  const visit = (index: number, remaining: number, used: number): void => {
    if (index < 0) {
      if (remaining === 0 && used < minimum) {
        minimum = used;
        best = [...counts];
      }
      return;
    }
    const coin = at(coins, index);
    for (let count = Math.floor(remaining / coin); count >= 0; count--) {
      counts[index] = count;
      visit(index - 1, remaining - count * coin, used + count);
    }
  };
  visit(coins.length - 1, amount, 0);
  return best;
}

it("matches independent exhaustive optimal count and descending ties when arbitrary coin subsets and amounts vary", () => {
  for (let mask = 0; mask < 16; mask++) {
    const coins = [1, ...[2, 3, 4, 5].filter((_, index) => (mask & (1 << index)) !== 0)];
    const table = ChangeTable.custom(
      Denominations.custom(coins.map((value) => checkedAmount(BigInt(value)))),
      circulatingCap(checkedAmount(36n)),
    );
    for (let amount = 0; amount <= 36; amount++) {
      expect(table.counts(checkedAmount(BigInt(amount)))).toEqual(enumerate(coins, amount));
    }
  }
});

it("conserves physical and numeric value when all small owned selections pay every covered debit", () => {
  const cap = circulatingCap(checkedAmount(100n));
  const denominations = Denominations.custom([1n, 3n, 4n].map(checkedAmount));
  const table = ChangeTable.custom(denominations, cap);
  for (let units = 0; units <= 2; units++)
    for (let threes = 0; threes <= 2; threes++)
      for (let fours = 0; fours <= 2; fours++) {
        const owned = Inventory.create(denominations, [units, threes, fours], cap);
        for (let debit = 0n; debit <= owned.value; debit++) {
          const payment = {
            type: "manual",
            debit: checkedAmount(debit),
            counts: owned.counts,
          } as const;
          expect(owned.pay(payment, table).value).toBe(
            payNumeric(owned.value, { type: "automatic", debit: checkedAmount(debit) }, cap),
          );
        }
      }
});
