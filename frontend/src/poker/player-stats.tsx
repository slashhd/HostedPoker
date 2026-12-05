import { useEffect, useRef, useState } from "react";
import type { LifetimeStats } from "../types/generated/protocol";
import { loadPlayerStats, type StatsResult } from "./player-stats-api";
import "./player-stats.css";

const amount = new Intl.NumberFormat("en");
const signedAmount = new Intl.NumberFormat("en", { signDisplay: "exceptZero" });

type StatsState = StatsResult | { readonly kind: "loading" };

export function PlayerStats() {
  const heading = useRef<HTMLHeadingElement>(null);
  const [state, setState] = useState<StatsState>({ kind: "loading" });

  useEffect(() => heading.current?.focus(), []);
  useEffect(() => {
    if (state.kind !== "loading") return;
    const controller = new AbortController();
    void loadPlayerStats(controller.signal).then(
      (result) => {
        if (!controller.signal.aborted) setState(result);
      },
      () => {
        if (controller.signal.aborted) return;
        setState({
          kind: "error",
          message: navigator.onLine
            ? "Could not load your saved stats. Try again."
            : "You appear to be offline. Check your connection and try again.",
        });
      },
    );
    return () => controller.abort();
  }, [state.kind]);

  return (
    <div className="player-stats">
      <div className="poker-title">
        <h1 ref={heading} tabIndex={-1}>
          Player Stats
        </h1>
        <p className="poker-muted">Lifetime results from completed hands saved to your account.</p>
      </div>
      {state.kind === "loaded" && BigInt(state.stats.handsPlayed) > 0n ? (
        <StatsTotals stats={state.stats} />
      ) : (
        <div className="poker-room-list player-stats-status">
          {state.kind === "loading" && <p role="status">Loading your stats…</p>}
          {state.kind === "guest" && (
            <p role="status">Saved stats are only available for registered accounts.</p>
          )}
          {state.kind === "error" && (
            <>
              <p className="error" role="alert">
                {state.message}
              </p>
              <button
                type="button"
                onClick={() => {
                  heading.current?.focus();
                  setState({ kind: "loading" });
                }}
              >
                Retry
              </button>
            </>
          )}
          {state.kind === "loaded" && (
            <p role="status">No saved hands yet. Play a hand to completion to start your stats.</p>
          )}
        </div>
      )}
    </div>
  );
}

function StatsTotals({ stats }: { readonly stats: LifetimeStats }) {
  const gained = BigInt(stats.chipsWon);
  const lost = BigInt(stats.chipsLost);
  const activity = [
    ["Hands played", amount.format(BigInt(stats.handsPlayed))],
    ["Hands won", amount.format(BigInt(stats.handsWon))],
    ["Showdowns played", amount.format(BigInt(stats.showdownsPlayed))],
    ["Showdowns won", amount.format(BigInt(stats.showdownsWon))],
  ] as const;
  const chips = [
    ["Net chips", signedAmount.format(gained - lost)],
    ["Chips gained", amount.format(gained)],
    ["Chips lost", amount.format(lost)],
    ["Biggest win", amount.format(BigInt(stats.biggestWin))],
    ["Biggest loss", amount.format(BigInt(stats.biggestLoss))],
  ] as const;
  const groups = [
    ["Hand activity", activity],
    ["Chip results", chips],
  ] as const;

  return (
    <div className="player-stats-groups">
      {groups.map(([label, metrics]) => (
        <section className="poker-room-list" key={label} aria-label={label}>
          <h2>{label}</h2>
          <dl className="player-stats-values">
            {metrics.map(([name, value]) => (
              <div key={name}>
                <dt>{name}</dt>
                <dd>{value}</dd>
              </div>
            ))}
          </dl>
        </section>
      ))}
    </div>
  );
}
