import type { VisibleCard } from "../types/generated/protocol";

const suits = {
  c: { name: "clubs", mark: "♣", red: false },
  d: { name: "diamonds", mark: "♦", red: true },
  h: { name: "hearts", mark: "♥", red: true },
  s: { name: "spades", mark: "♠", red: false },
};

export function PlayingCard({ card }: { readonly card: VisibleCard }) {
  const suitCode = card.slice(-1).toLowerCase();
  if (suitCode !== "c" && suitCode !== "d" && suitCode !== "h" && suitCode !== "s") {
    return <span className="poker-card">{card}</span>;
  }
  const suit = suits[suitCode];
  const rawRank = card.slice(0, -1);
  const rank = rawRank === "T" ? "10" : rawRank;
  return (
    <span
      className="poker-card"
      data-red={suit.red}
      role="img"
      aria-label={`${rank} of ${suit.name}`}
    >
      <span aria-hidden="true" className="poker-rank">
        {rank}
      </span>
      <span aria-hidden="true" className="poker-suit">
        {suit.mark}
      </span>
    </span>
  );
}
