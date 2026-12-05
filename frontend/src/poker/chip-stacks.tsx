import "./poker-pieces.css";

const number = new Intl.NumberFormat("en");

export type ChipPicker = {
  readonly selected: ReadonlyMap<string, number>;
  readonly add: (denomination: string) => void;
  readonly disabled: boolean;
};

export function ChipStacks({
  inventory,
  label = "Chip stacks",
  picker,
}: {
  readonly inventory: readonly { readonly denomination: string; readonly count: number }[] | null;
  readonly label?: string;
  readonly picker?: ChipPicker | undefined;
}) {
  if (!inventory?.some((chip) => chip.count > 0)) return null;

  return (
    <ul className="chip-stacks" aria-label={label}>
      {inventory.map(({ denomination, count }, index) => {
        if (count === 0) return null;
        const selected = picker?.selected.get(denomination) ?? 0;
        return (
          <li className="chip-stack" key={denomination}>
            {picker ? (
              <button
                className="chip-face chip-pick"
                type="button"
                data-tone={index % 5}
                data-depth={Math.min(count, 3)}
                aria-label={`Add ${denomination} chip`}
                disabled={picker.disabled || selected >= count}
                onClick={() => picker.add(denomination)}
              >
                {denomination}
              </button>
            ) : (
              <span className="chip-face" data-tone={index % 5} data-depth={Math.min(count, 3)}>
                {denomination}
              </span>
            )}
            <span className="chip-count">× {number.format(count)}</span>
            {selected > 0 && <span className="chip-count">{number.format(selected)} selected</span>}
          </li>
        );
      })}
    </ul>
  );
}
