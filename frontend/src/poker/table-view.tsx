import { useState } from "react";
import type {
  HandCategory,
  RoomSnapshot,
  SeatView,
  VisibleCard,
} from "../types/generated/protocol";
import { type ChipPicker, ChipStacks } from "./chip-stacks";
import { ChipWager, useChipWager } from "./chip-wager";
import { type HandCommands, HandControls } from "./hand-controls";
import { PlayingCard } from "./playing-card";
import { PotDisplay } from "./pot-display";
import type { SubmitRoomSettings } from "./settings-draft";
import { TableSettings } from "./table-settings";

type Props = {
  readonly snapshot: RoomSnapshot;
  readonly code: string | undefined;
  readonly leaving: boolean;
  readonly issue: string | undefined;
  readonly leave: () => void;
  readonly hand: HandCommands;
  readonly settingsChange: {
    readonly saving: boolean;
    readonly saved: boolean;
    readonly issue: string | undefined;
    readonly save: SubmitRoomSettings;
  };
};

const chipFormat = new Intl.NumberFormat("en");
const handCategory: Record<HandCategory["type"], string> = {
  high_card: "High card",
  pair: "Pair",
  two_pair: "Two pair",
  three_of_a_kind: "Three of a kind",
  straight: "Straight",
  flush: "Flush",
  full_house: "Full house",
  four_of_a_kind: "Four of a kind",
  straight_flush: "Straight flush",
};

function Seat({
  seat,
  own,
  revealed,
  category,
  blind,
  picker,
}: {
  readonly seat: SeatView;
  readonly own: boolean;
  readonly revealed?: readonly VisibleCard[] | undefined;
  readonly category?: HandCategory | undefined;
  readonly blind: "Small Blind" | "Big Blind" | undefined;
  readonly picker?: ChipPicker | undefined;
}) {
  const unavailable = seat.inventory?.filter((chip) => chip.count === 0);
  return (
    <article className="poker-seat" data-own={own} aria-label={own ? "Your seat" : "Opponent seat"}>
      <p>
        <strong>{seat.displayName}</strong>
        {own && " (you)"}
      </p>
      {blind && <span className="poker-blind">{blind}</span>}
      <p className="poker-felt-muted">{chipFormat.format(BigInt(seat.stack))} chips</p>
      <ChipStacks inventory={seat.inventory} picker={picker} />
      {unavailable && unavailable.length > 0 && (
        <p className="poker-felt-muted">
          Out of stock: {unavailable.map((chip) => chip.denomination).join(", ")}
        </p>
      )}
      {revealed && revealed.length > 0 && (
        <section className="poker-own-cards" aria-label="Showdown cards">
          {revealed.map((card) => (
            <PlayingCard key={card} card={card} />
          ))}
        </section>
      )}
      {category && <p className="poker-felt-muted">{handCategory[category.type]}</p>}
    </article>
  );
}

export function TableView({ snapshot, code, leaving, issue, leave, hand, settingsChange }: Props) {
  const [copyNote, setCopyNote] = useState<string>();
  const ownId = snapshot.recipient.playerId;
  const own = snapshot.seats.find((seat) => seat.playerId === ownId);
  const opponents = snapshot.seats.filter((seat) => seat.playerId !== ownId);
  const reveals = snapshot.settlement.type === "committed" ? snapshot.showdownReveals : [];
  const wager = useChipWager(snapshot, own, hand.busy);
  function blindAt(index: SeatView["seatIndex"]) {
    if (snapshot.settlement.type === "committed") return undefined;
    if (snapshot.blinds?.small === index) return "Small Blind";
    if (snapshot.blinds?.big === index) return "Big Blind";
    return undefined;
  }

  return (
    <div className="poker-table-view">
      <div className="poker-title poker-bar">
        <div>
          <h1>{snapshot.settings.name}</h1>
          <p className="poker-muted" role="status">
            {snapshot.seats.length} of {snapshot.settings.seats} seats occupied · Live table
          </p>
        </div>
        <button type="button" onClick={leave} disabled={hand.busy}>
          Leave table
        </button>
      </div>
      {code && (
        <section className="poker-share" aria-label="Invitation">
          <span>Table code</span>
          <output className="poker-code" aria-label="Table code">
            {code}
          </output>
          <button
            className="primary"
            type="button"
            onClick={() => {
              if (!navigator.clipboard) {
                setCopyNote("Select the code to copy it.");
                return;
              }
              void navigator.clipboard.writeText(code).then(
                () => setCopyNote("Code copied."),
                () => setCopyNote("Select the code to copy it."),
              );
            }}
          >
            Copy code
          </button>
          {copyNote && <span role="status">{copyNote}</span>}
        </section>
      )}
      {issue && (
        <p className="error" role="alert">
          {issue}
        </p>
      )}
      {leaving && <p role="status">Releasing your seat…</p>}
      <section className="poker-felt" aria-label="Poker table">
        <div className="poker-opponents">
          {opponents.map((seat) => (
            <Seat
              key={seat.playerId}
              seat={seat}
              own={false}
              blind={blindAt(seat.seatIndex)}
              revealed={reveals.find((reveal) => reveal.playerId === seat.playerId)?.cards}
              category={reveals.find((reveal) => reveal.playerId === seat.playerId)?.category}
            />
          ))}
          {snapshot.seats.length < snapshot.settings.seats && (
            <div className="poker-seat">
              <p>
                {snapshot.settings.seats - snapshot.seats.length === 1
                  ? "Open seat"
                  : `${snapshot.settings.seats - snapshot.seats.length} open seats`}
              </p>
              <p className="poker-felt-muted">Share the table code to invite a player.</p>
            </div>
          )}
        </div>
        <div className="poker-board">
          <h2>Texas Hold’em</h2>
          <section className="poker-board-slots" aria-label="Community cards">
            {[0, 1, 2, 3, 4].map((slot) => {
              const card = snapshot.board[slot];
              return card ? (
                <PlayingCard card={card} key={slot} />
              ) : (
                <span key={slot} aria-hidden="true" />
              );
            })}
          </section>
          <PotDisplay snapshot={snapshot} />
        </div>
        {own && (
          <div className="poker-player">
            {snapshot.recipient.ownCards.length > 0 && (
              <section className="poker-own-cards" aria-label="Your cards">
                {snapshot.recipient.ownCards.map((card) => (
                  <PlayingCard key={card} card={card} />
                ))}
              </section>
            )}
            <Seat
              seat={own}
              own
              blind={blindAt(own.seatIndex)}
              picker={wager?.picker}
              category={reveals.find((reveal) => reveal.playerId === ownId)?.category}
            />
            {wager && <ChipWager wager={wager} act={hand.act} />}
          </div>
        )}
      </section>
      <HandControls
        snapshot={snapshot}
        commands={hand}
        chipDraftActive={wager !== undefined && wager.payment.debit > 0n}
      />
      <TableSettings snapshot={snapshot} leaving={leaving} {...settingsChange} />
    </div>
  );
}
