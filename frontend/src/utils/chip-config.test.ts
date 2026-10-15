import { expect, it } from "vitest";
import { circulatingCap } from "./change";
import { ChipConfig } from "./chips";
import { ChipError, checkedAmount } from "./money";

const cap = circulatingCap(checkedAmount(1000000n));
const bounds = {
  smallBlind: checkedAmount(1n),
  bigBlind: checkedAmount(2n),
  minimum: checkedAmount(10n),
  starting: checkedAmount(12n),
  maximum: checkedAmount(100000n),
};
it.each([
  { smallBlind: checkedAmount(0n) },
  { smallBlind: checkedAmount(2n) },
  { bigBlind: checkedAmount(11n) },
  { minimum: checkedAmount(13n) },
  { starting: checkedAmount(100001n) },
  { maximum: checkedAmount(100001n) },
])("rejects unordered settings when overrides are %s", (overrides) => {
  const input = { ...bounds, ...overrides };
  expect(() => ChipConfig.automatic(input, cap)).toThrow(ChipError);
});
it.each([
  { template: [{ value: checkedAmount(1n), count: 11 }] },
  { template: [{ value: checkedAmount(1n), count: 13 }] },
  {
    template: Array.from({ length: 9 }, (_, index) => ({
      value: checkedAmount(BigInt(index + 1)),
      count: 0,
    })),
  },
])(
  "rejects malformed custom templates without changing input when template is $template",
  ({ template }) => {
    const input = structuredClone(template);
    expect(() => ChipConfig.custom(bounds, input, cap)).toThrow(ChipError);
    expect(input).toEqual(template);
  },
);
it("rejects settings exceeding their room cap when the monetary domain itself remains valid", () => {
  const smallerCap = circulatingCap(checkedAmount(100n));
  expect(() => ChipConfig.automatic(bounds, smallerCap)).toThrow(ChipError);
});
