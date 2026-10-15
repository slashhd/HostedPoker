import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import wireFixtures from "../types/generated/fixtures.json";
import { ProtocolValidationError, parseServerMessage } from "../types/protocol";
import { ChangeTable, circulatingCap, Denominations, SolverCache } from "./change";
import { ChipConfig, Inventory, type Payment, payNumeric } from "./chips";
import fixtures from "./fixtures/chips.json";
import {
  addMoney,
  at,
  ChipError,
  checkedAmount,
  formatMoney,
  MAX_AMOUNT,
  parseCount,
  parseMoney,
  subtractMoney,
} from "./money";

const cap = circulatingCap(parseMoney("1000000"));
const bounds = {
  smallBlind: parseMoney("1"),
  bigBlind: parseMoney("2"),
  minimum: parseMoney("2"),
  starting: parseMoney("2000"),
  maximum: parseMoney("100000"),
};
function physical(inventory: Inventory) {
  return {
    values: inventory.denominations.values.map(String),
    counts: inventory.counts,
    value: formatMoney(inventory.value),
  };
}
function outcome<T>(run: () => T): { readonly ok: T } | { readonly error: string } {
  try {
    return { ok: run() };
  } catch (error) {
    if (error instanceof ChipError) return { error: error.code };
    throw error;
  }
}

describe("Rust parity and optimal change", () => {
  it("matches on-disk oracle bytes when regenerated from actual Rust APIs", () => {
    const output = execFileSync(
      "cargo",
      [
        "run",
        "--locked",
        "--manifest-path",
        "backend/Cargo.toml",
        "--example",
        "export_chip_fixtures",
        "--",
        "--check",
      ],
      {
        cwd: fileURLToPath(new URL("../../../", import.meta.url)),
        env: { ...process.env, RUSTFLAGS: "-D warnings" },
        encoding: "utf8",
        timeout: 120000,
      },
    );
    expect(output).toContain("Chip fixture bytes match");
  }, 120000);
  it.each([...fixtures.changes, fixtures.maximumChange])(
    "matches custom change when amount is $amount and denominations are $values",
    (fixture) => {
      const table = ChangeTable.custom(
        Denominations.custom(fixture.values.map(parseMoney)),
        circulatingCap(parseMoney(fixture.cap)),
      );
      const counts = table.counts(parseMoney(fixture.amount));
      expect(counts).toEqual(fixture.counts);
    },
  );
  it.each(fixtures.admissions)(
    "matches automatic admission when buy-in is $buyIn and circulation is $circulating",
    (fixture) => {
      const config = ChipConfig.automatic(bounds, cap);
      const result = outcome(() =>
        physical(config.admit(parseMoney(fixture.buyIn), parseMoney(fixture.circulating))),
      );
      expect(result).toEqual(fixture.result);
    },
  );
  it.each(fixtures.customAdmissions)(
    "preserves the fixed custom template when buy-in is $buyIn",
    (fixture) => {
      const config = ChipConfig.custom(
        { ...bounds, starting: parseMoney("12") },
        [
          { value: parseMoney("4"), count: 3 },
          { value: parseMoney("1"), count: 0 },
          { value: parseMoney("3"), count: 0 },
        ],
        cap,
      );
      const result = outcome(() =>
        physical(config.admit(parseMoney(fixture.buyIn), checkedAmount(0n))),
      );
      expect(result).toEqual(fixture.result);
      expect(config.bounds.minimum).toBe(12n);
      expect(config.bounds.maximum).toBe(12n);
    },
  );
  it.each(fixtures.playable)(
    "reserves playable small chips when selected buy-in is $buyIn",
    (fixture) => {
      const config = ChipConfig.automatic(
        { ...bounds, bigBlind: parseMoney("20"), minimum: parseMoney("20") },
        cap,
      );
      const result = outcome(() =>
        physical(config.admit(parseMoney(fixture.buyIn), checkedAmount(0n))),
      );
      expect(result).toEqual(fixture.result);
    },
  );
  it.each(fixtures.payments)(
    "matches physical and numeric payment when debit is $debit and selection is $selection",
    (fixture) => {
      const denominations = Denominations.custom([1n, 3n, 4n].map(checkedAmount));
      const owned = Inventory.create(denominations, [0, 0, 3], cap);
      const table = ChangeTable.custom(denominations, cap);
      const payment: Payment =
        fixture.selection === null
          ? { type: "automatic", debit: parseMoney(fixture.debit) }
          : { type: "manual", debit: parseMoney(fixture.debit), counts: fixture.selection };
      const result = outcome(() => physical(owned.pay(payment, table)));
      expect(result).toEqual(fixture.physical);
      expect(outcome(() => formatMoney(payNumeric(owned.value, payment, cap)))).toEqual(
        fixture.numeric,
      );
      expect(owned.counts).toEqual([0, 0, 3]);
    },
  );
  it("retains full SQLite money precision when values exceed the JS safe integer limit", () => {
    const value = parseMoney("9007199254740993");
    const result = addMoney(value, parseMoney("1"));
    expect(formatMoney(result)).toBe("9007199254740994");
    expect(subtractMoney(checkedAmount(MAX_AMOUNT), value)).toBe(MAX_AMOUNT - value);
  });
});

describe("unsafe input and resource limits", () => {
  it.each(fixtures.amounts)("agrees with Rust parsing when input is $text", (fixture) => {
    const result = outcome(() => parseMoney(fixture.text));
    expect("ok" in result).toBe(fixture.valid);
  });
  it.each([1, 9007199254740992, 1n, null, {}, [], NaN, Infinity])(
    "rejects non-string money when input is %s",
    (input) => {
      expect(() => parseMoney(input)).toThrow(ChipError);
    },
  );
  it.each(fixtures.invalidDenominations)(
    "rejects invalid Rust denomination input when values are $values",
    (fixture) => {
      expect(() => Denominations.custom(fixture.values.map(parseMoney))).toThrow(ChipError);
    },
  );
  it.each([0n, 1000001n, MAX_AMOUNT])(
    "rejects allocation caps before table construction when cap is %s",
    (value) => {
      expect(() => circulatingCap(checkedAmount(value))).toThrow(ChipError);
    },
  );
  it.each([-1, 1.5, 4294967296, NaN, Infinity, "1"])(
    "rejects invalid u32 counts when count is %j",
    (count) => {
      expect(() => parseCount(count)).toThrow(ChipError);
    },
  );
  it("bounds retained DP backing storage when maximum-cap tables churn", () => {
    const cache = new SolverCache();
    for (let coin = 2n; coin <= 10n; coin++) {
      cache.withTable(
        Denominations.custom([checkedAmount(1n), checkedAmount(coin)]),
        cap,
        (table) => table.counts(parseMoney("1000000")),
      );
    }
    expect(cache.stats).toEqual({ entries: 8, builds: 9, bytes: 32000032 });
  });
  it("reuses sorted denomination tables when only requested amounts change", () => {
    const cache = new SolverCache();
    for (const amount of [0n, 6n, 11n])
      cache.withTable(Denominations.custom([4n, 1n, 3n].map(checkedAmount)), cap, (table) =>
        table.counts(checkedAmount(amount)),
      );
    expect(cache.stats.builds).toBe(1);
  });
  it.each([4294967295, 1000001])(
    "rejects over-cap inventory without changing its input when count is %s",
    (count) => {
      const counts = Object.freeze([count]);
      expect(() =>
        Inventory.create(Denominations.custom([checkedAmount(1n)]), counts, cap),
      ).toThrow(ChipError);
      expect(counts).toEqual([count]);
    },
  );
  it.each([0, "01", "9223372036854775808"])(
    "rejects malformed wire before any balance-store mutation when stack is %j",
    (stack) => {
      const source = at(wireFixtures.server, 3);
      const input = {
        ...source,
        snapshot: {
          ...source.snapshot,
          seats: source.snapshot?.seats?.map((seat) => ({ ...seat, stack })),
        },
      };
      const original = structuredClone(input);
      let mutations = 0;
      const receive = () => {
        parseServerMessage(input);
        mutations++;
      };
      expect(receive).toThrow(ProtocolValidationError);
      expect(mutations).toBe(0);
      expect(input).toEqual(original);
    },
  );
});
