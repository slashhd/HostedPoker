import { type SubmitEvent, useEffect, useId, useState } from "react";
import type {
  HandId,
  LegalAction,
  PlayerAction,
  RoomSnapshot,
  UnixMillis,
} from "../types/generated/protocol";
import { parseWireChipAmount } from "../utils/money";
import { type GameIssue, gameIssueMessage } from "./table-command-issues";
import "./hand-controls.css";

export type HandCommands = {
  readonly busy: boolean;
  readonly issue: GameIssue | undefined;
  readonly start: () => void;
  readonly act: (action: PlayerAction) => void;
  readonly retry: () => void;
  readonly skip: (handId: HandId) => void;
};

const phaseLabel: Record<RoomSnapshot["phase"]["type"], string> = {
  waiting: "Waiting to deal",
  preflop: "Preflop",
  flop: "Flop",
  turn: "Turn",
  river: "River",
  settling: "Saving hand",
  result_display: "Hand complete",
  paused: "Paused",
  persistence_failed: "Saving failed",
  closed: "Table closed",
};
const format = new Intl.NumberFormat("en");

export function HandControls({
  snapshot,
  commands,
  chipDraftActive,
}: {
  readonly snapshot: RoomSnapshot;
  readonly commands: HandCommands;
  readonly chipDraftActive: boolean;
}) {
  const { busy, issue, start, act, retry, skip } = commands;
  const { recipient, turn, phase, settlement, lastResult, seats, adminId, resultHold } = snapshot;
  const admin = recipient.playerId === adminId;
  const ownTurn = turn?.playerId === recipient.playerId;
  const actingName = seats.find((seat) => seat.playerId === turn?.playerId)?.displayName;
  const betting =
    phase.type === "preflop" ||
    phase.type === "flop" ||
    phase.type === "turn" ||
    phase.type === "river";
  const readyCount = seats.filter(
    (seat) => seat.status.type !== "sitting_out" && BigInt(seat.stack) > 0n,
  ).length;
  const canStart =
    admin &&
    resultHold === null &&
    readyCount >= 2 &&
    (phase.type === "waiting" || phase.type === "result_display");
  const committed =
    settlement.type === "committed" && settlement.handId === lastResult?.handId ? lastResult : null;
  const ownSeat = seats.find((seat) => seat.playerId === recipient.playerId);

  return (
    <section className="poker-room-list hand-controls" aria-labelledby="hand-heading">
      <div className="poker-bar">
        <h2 id="hand-heading">{phaseLabel[phase.type]}</h2>
        {canStart && (
          <button className="primary" type="button" disabled={busy} onClick={start}>
            Start hand
          </button>
        )}
      </div>
      {phase.type === "waiting" && !canStart && (
        <p className="poker-muted">
          {readyCount < 2
            ? "Two ready players are needed to deal."
            : "The host can start the hand."}
        </p>
      )}
      {betting && turn && (
        <div className="poker-bar hand-turn">
          <p role="status">
            {ownTurn ? "Your turn" : `Waiting for ${actingName ?? "the next player"}`}
          </p>
          <Countdown key={turn.turnId} deadline={turn.deadline} serverTime={snapshot.serverTime} />
        </div>
      )}
      {betting && ownTurn && turn && (
        <div className="hand-actions">
          {recipient.legalActions.map((legal) => (
            <ActionControl
              key={`${turn.turnId}-${legal.type}`}
              legal={legal}
              busy={busy || chipDraftActive}
              commitment={ownSeat?.streetCommitment ?? "0"}
              act={act}
            />
          ))}
        </div>
      )}
      {settlement.type === "pending" && (
        <p role="status">Saving the result. Stacks update after the save is confirmed.</p>
      )}
      {settlement.type === "failed" && (
        <>
          <p role="status">The result could not be saved. Stacks are unchanged.</p>
          {admin && (
            <button className="primary" type="button" disabled={busy} onClick={retry}>
              Retry saving hand
            </button>
          )}
        </>
      )}
      {issue && (
        <p className="error" role="alert">
          {gameIssueMessage(issue)}
        </p>
      )}
      {busy && (
        <p className="poker-muted" role="status">
          Waiting for the server…
        </p>
      )}
      {committed && (
        <section className="hand-result" aria-labelledby="hand-result-heading">
          <h3 id="hand-result-heading">Hand result saved</h3>
          {resultHold && (
            <div className="poker-bar">
              <p>
                Result display:{" "}
                <Countdown
                  key={resultHold.handId}
                  deadline={resultHold.deadline}
                  serverTime={snapshot.serverTime}
                />
              </p>
              <p role="status">
                {resultHold.votedPlayerIds.length} / {resultHold.requiredVotes} voted to skip
              </p>
              {resultHold.canVote && (
                <button type="button" disabled={busy} onClick={() => skip(resultHold.handId)}>
                  Skip result
                </button>
              )}
            </div>
          )}
          <ul>
            {committed.players.map((player) => {
              const seat = seats.find((item) => item.playerId === player.playerId);
              const net = BigInt(player.net);
              return (
                <li key={player.playerId}>
                  <span>
                    {seat?.displayName ?? "Departed player"}
                    {BigInt(player.award) > 0n && (
                      <strong> · Won {format.format(BigInt(player.award))} chips</strong>
                    )}
                  </span>
                  <span>
                    {net > 0n ? "+" : ""}
                    {format.format(net)} chips
                  </span>
                </li>
              );
            })}
          </ul>
        </section>
      )}
    </section>
  );
}

function Countdown({
  deadline,
  serverTime,
}: {
  readonly deadline: UnixMillis;
  readonly serverTime: UnixMillis;
}) {
  const [endsAt] = useState(
    () => performance.now() + Number(BigInt(deadline) - BigInt(serverTime)),
  );
  const [now, setNow] = useState(() => performance.now());
  useEffect(() => {
    const timer = window.setInterval(() => setNow(performance.now()), 250);
    return () => window.clearInterval(timer);
  }, []);
  return (
    <span className="poker-muted">{Math.max(0, Math.ceil((endsAt - now) / 1000))} s left</span>
  );
}

type ActionProps = {
  readonly legal: LegalAction;
  readonly busy: boolean;
  readonly commitment: string;
  readonly act: (action: PlayerAction) => void;
};

function ActionControl({ legal, busy, commitment, act }: ActionProps) {
  switch (legal.type) {
    case "fold":
      return (
        <button type="button" disabled={busy} onClick={() => act({ type: "fold" })}>
          Fold
        </button>
      );
    case "check":
      return (
        <button
          className="primary"
          type="button"
          disabled={busy}
          onClick={() => act({ type: "check" })}
        >
          Check
        </button>
      );
    case "call":
      return (
        <button
          className="primary"
          type="button"
          disabled={busy}
          onClick={() => act({ type: "call", paymentSelection: null })}
        >
          Call {format.format(BigInt(legal.debit))}
        </button>
      );
    case "all_in":
      return (
        <button
          type="button"
          disabled={busy}
          onClick={() => act({ type: "all_in", paymentSelection: null })}
        >
          All-in to {format.format(BigInt(legal.toAmount))}
        </button>
      );
    case "bet":
    case "raise":
      return <Wager legal={legal} busy={busy} commitment={commitment} act={act} />;
  }
}

function Wager({
  legal,
  busy,
  commitment,
  act,
}: Omit<ActionProps, "legal"> & {
  readonly legal: Extract<LegalAction, { type: "bet" | "raise" }>;
}) {
  const id = useId();
  const [value, setValue] = useState<string>(legal.minimumToAmount);
  const toAmount = parseWireChipAmount(value);
  const amount = toAmount === undefined ? undefined : BigInt(toAmount);
  const valid =
    amount !== undefined &&
    amount >= BigInt(legal.minimumToAmount) &&
    amount <= BigInt(legal.maximumToAmount);
  const action = legal.type === "bet" ? "Bet" : "Raise";

  function submit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    if (valid && toAmount !== undefined && !busy)
      act({ type: legal.type, toAmount, paymentSelection: null });
  }

  return (
    <form className="hand-wager" onSubmit={submit}>
      <label htmlFor={id}>{action} to</label>
      <div className="poker-bar">
        <input
          id={id}
          value={value}
          onChange={(event) => setValue(event.currentTarget.value)}
          inputMode="numeric"
          maxLength={19}
          aria-describedby={`${id}-bounds`}
          readOnly={busy}
        />
        <button type="submit" disabled={!valid || busy}>
          {action}
        </button>
      </div>
      <p id={`${id}-bounds`} className="poker-muted">
        {format.format(BigInt(legal.minimumToAmount))}–
        {format.format(BigInt(legal.maximumToAmount))} total
        {valid && amount !== undefined
          ? ` · ${format.format(amount - BigInt(commitment))} more chips`
          : ""}
      </p>
    </form>
  );
}
