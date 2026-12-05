import { useState } from "react";
import type {
  ChipSelection,
  LegalAction,
  PlayerAction,
  RoomSnapshot,
  SeatView,
} from "../types/generated/protocol";
import { parseChipSelection } from "../types/protocol";
import { parseWireChipAmount } from "../utils/money";
import type { ChipPicker } from "./chip-stacks";

type Selection = ReadonlyMap<string, number>;
const empty: Selection = new Map();
const number = new Intl.NumberFormat("en");

type Payment = {
  readonly debit: bigint;
  readonly to: bigint;
  readonly selection: readonly ChipSelection[];
};

function selectedAction(legal: readonly LegalAction[], payment: Payment): PlayerAction | undefined {
  for (const choice of legal) {
    switch (choice.type) {
      case "call":
        if (payment.debit === BigInt(choice.debit)) {
          return { type: "call", paymentSelection: payment.selection };
        }
        break;
      case "bet":
      case "raise": {
        if (
          payment.to >= BigInt(choice.minimumToAmount) &&
          payment.to <= BigInt(choice.maximumToAmount)
        ) {
          const toAmount = parseWireChipAmount(payment.to.toString());
          if (toAmount !== undefined) {
            return { type: choice.type, toAmount, paymentSelection: payment.selection };
          }
        }
        break;
      }
      case "all_in":
        if (payment.to === BigInt(choice.toAmount)) {
          return { type: "all_in", paymentSelection: payment.selection };
        }
        break;
      case "fold":
      case "check":
        break;
    }
  }
  return undefined;
}

export function useChipWager(snapshot: RoomSnapshot, seat: SeatView | undefined, busy: boolean) {
  const [draft, setDraft] = useState<{ readonly context: string; readonly counts: Selection }>();
  const legal = snapshot.recipient.legalActions;
  const inventory = seat?.inventory;
  const turn = snapshot.turn;
  const enabled =
    seat !== undefined &&
    inventory != null &&
    turn?.playerId === snapshot.recipient.playerId &&
    snapshot.settings.visualsEnabled &&
    snapshot.settings.chipMode.type !== "numeric" &&
    legal.some((action) => action.type !== "fold" && action.type !== "check");
  const context = `${snapshot.roomId}:${snapshot.incarnationId}:${snapshot.handId}:${turn?.turnId}:${snapshot.revision}`;
  const counts = enabled && draft?.context === context ? draft.counts : empty;
  if (!enabled) return undefined;

  const selection: ChipSelection[] = [];
  let debit = 0n;
  for (const chip of inventory) {
    const count = counts.get(chip.denomination) ?? 0;
    if (count === 0) continue;
    selection.push(parseChipSelection({ denomination: chip.denomination, count }));
    debit += BigInt(chip.denomination) * BigInt(count);
  }
  const payment = { debit, to: BigInt(seat.streetCommitment) + debit, selection };
  const action = debit === 0n ? undefined : selectedAction(legal, payment);
  const picker: ChipPicker = {
    selected: counts,
    disabled: busy,
    add: (denomination) => {
      if (busy) return;
      const chip = inventory.find((candidate) => candidate.denomination === denomination);
      if (!chip) return;
      setDraft((previous) => {
        const previousCounts = previous?.context === context ? previous.counts : empty;
        const count = previousCounts.get(denomination) ?? 0;
        if (count >= chip.count) return previous;
        return { context, counts: new Map(previousCounts).set(denomination, count + 1) };
      });
    },
  };
  return { picker, payment, action, clear: () => setDraft(undefined) };
}

type Wager = NonNullable<ReturnType<typeof useChipWager>>;

export function ChipWager({
  wager,
  act,
}: {
  readonly wager: Wager;
  readonly act: (action: PlayerAction) => void;
}) {
  const { action, payment, picker, clear } = wager;
  if (payment.debit === 0n) return <p className="chip-wager">Select chips to place a wager.</p>;

  const verb = action?.type === "all_in" ? "all-in" : action?.type;
  return (
    <div className="chip-wager">
      <p aria-live="polite">
        Selected: {number.format(payment.debit)} chips · {number.format(payment.to)} total
      </p>
      {!action && <p>Choose an amount within the allowed limits.</p>}
      <div className="chip-wager-actions">
        <button
          className="primary"
          type="button"
          disabled={!action || picker.disabled}
          onClick={() => {
            if (action && !picker.disabled) act(action);
          }}
        >
          {verb === undefined ? "Confirm wager" : `Confirm ${verb}`}
        </button>
        <button type="button" onClick={clear} disabled={picker.disabled}>
          Clear selection
        </button>
      </div>
    </div>
  );
}
