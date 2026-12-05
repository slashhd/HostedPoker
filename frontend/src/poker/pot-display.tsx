import type { RoomSnapshot } from "../types/generated/protocol";
import { ChipStacks } from "./chip-stacks";

const number = new Intl.NumberFormat("en");

export function PotDisplay({ snapshot }: { readonly snapshot: RoomSnapshot }) {
  const contested = snapshot.pots.reduce((sum, pot) => sum + BigInt(pot.amount), 0n);
  const total = snapshot.seats.reduce((sum, seat) => sum + BigInt(seat.handCommitment), 0n);
  const uncalled = total - contested;
  return (
    <section className="poker-pot" aria-label="Pot">
      <p>Pot: {number.format(total)} chips</p>
      {uncalled > 0n && (
        <p className="poker-felt-muted">Includes {number.format(uncalled)} uncalled chips.</p>
      )}
      {snapshot.settings.visualsEnabled && (
        <ChipStacks inventory={snapshot.potInventory} label="Pot chips" />
      )}
    </section>
  );
}
