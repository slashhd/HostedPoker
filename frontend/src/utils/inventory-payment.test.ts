import { describe, expect, it } from "vitest";
import { ChangeTable, circulatingCap, Denominations } from "./change";
import { Inventory, payNumeric } from "./chips";
import { ChipError, checkedAmount } from "./money";

const cap = circulatingCap(checkedAmount(1000n));

describe("automatic inventory debit policy", () => {
  it.each([
    {
      name: "preserves every count for zero debit",
      values: [1n, 3n, 4n],
      counts: [12, 0, 2],
      debit: 0n,
      remaining: [12, 0, 2],
    },
    {
      name: "zeroes every count for all-in",
      values: [1n, 3n, 4n],
      counts: [12, 0, 2],
      debit: 20n,
      remaining: [0, 0, 0],
    },
    {
      name: "subtracts the owned canonical debit before considering largest-first",
      values: [1n, 3n, 4n],
      counts: [8, 3, 3],
      debit: 6n,
      remaining: [8, 1, 3],
    },
    {
      name: "uses largest-first owned chips without change when they cover the debit",
      values: [1n, 3n, 4n],
      counts: [2, 0, 3],
      debit: 6n,
      remaining: [0, 0, 2],
    },
    {
      name: "breaks only the smallest suitable owned chip with five denominations",
      values: [1n, 3n, 4n, 10n, 25n],
      counts: [0, 0, 2, 2, 1],
      debit: 2n,
      remaining: [2, 0, 1, 2, 1],
    },
    {
      name: "uses an exact owned subset before breaking a chip when largest-first fails",
      values: [1n, 4n, 6n, 9n, 20n],
      counts: [0, 3, 0, 1, 0],
      debit: 12n,
      remaining: [0, 0, 0, 1, 0],
    },
    {
      name: "adds change only for the broken chip after spending owned chips",
      values: [1n, 3n, 4n],
      counts: [0, 0, 3],
      debit: 6n,
      remaining: [2, 0, 1],
    },
    {
      name: "preserves untouched holdings across eight denominations",
      values: [1n, 3n, 4n, 10n, 25n, 50n, 100n, 200n],
      counts: [0, 0, 2, 2, 1, 1, 1, 1],
      debit: 2n,
      remaining: [2, 0, 1, 2, 1, 1, 1, 1],
    },
  ])("$name", ({ values, counts, debit, remaining }) => {
    const denominations = Denominations.custom(values.map(checkedAmount));
    const table = ChangeTable.custom(denominations, cap);
    const owned = Inventory.create(denominations, counts, cap);

    const result = owned.pay({ type: "automatic", debit: checkedAmount(debit) }, table);

    expect(result.counts).toEqual(remaining);
    expect(result.value).toBe(owned.value - debit);
    expect(owned.counts).toEqual(counts);
  });

  it.each([0n, 20n])("does not ask the solver for zero or all-in debit %s", (debit) => {
    const denominations = Denominations.custom([1n, 3n, 4n].map(checkedAmount));
    const owned = Inventory.create(denominations, [12, 0, 2], cap);

    const result = owned.pay(
      { type: "automatic", debit: checkedAmount(debit) },
      {
        denominations,
        cap,
        counts: () => {
          throw new ChipError("SolverInvariant");
        },
      },
    );

    expect(result.counts).toEqual(debit === 0n ? [12, 0, 2] : [0, 0, 0]);
  });
});

describe("manual and numeric payment compatibility", () => {
  it.each([
    { debit: 4n, selection: [0, 0, 1], remaining: [7, 2, 2] },
    { debit: 2n, selection: [0, 0, 1], remaining: [9, 2, 2] },
    { debit: 2n, selection: [0, 0, 2], remaining: [9, 2, 2] },
    { debit: 6n, selection: [6, 0, 2], remaining: [5, 2, 2] },
    { debit: 0n, selection: [3, 0, 1], remaining: [7, 2, 3] },
  ])("returns unused selected chips with necessary change for debit $debit", (fixture) => {
    const denominations = Denominations.custom([1n, 3n, 4n].map(checkedAmount));
    const table = ChangeTable.custom(denominations, cap);
    const owned = Inventory.create(denominations, [7, 2, 3], cap);

    const result = owned.pay(
      { type: "manual", debit: checkedAmount(fixture.debit), counts: fixture.selection },
      table,
    );

    expect(result.counts).toEqual(fixture.remaining);
    expect(result.value).toBe(owned.value - fixture.debit);
    expect(owned.counts).toEqual([7, 2, 3]);
  });

  it.each([0n, 6n, 20n])("subtracts numeric debit %s without an inventory", (debit) => {
    expect(
      payNumeric(checkedAmount(20n), { type: "automatic", debit: checkedAmount(debit) }, cap),
    ).toBe(20n - debit);
  });
});
