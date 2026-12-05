import { configuration } from "../config";
import type { LifetimeStats } from "../types/generated/protocol";
import { parseRestResponse } from "../types/protocol";

export type StatsResult =
  | { readonly kind: "loaded"; readonly stats: LifetimeStats }
  | { readonly kind: "guest" }
  | { readonly kind: "error"; readonly message: string };

export async function loadPlayerStats(signal: AbortSignal): Promise<StatsResult> {
  const response = await fetch(`${configuration.apiBasePath}/me/stats`, {
    credentials: "same-origin",
    cache: "no-store",
    redirect: "error",
    signal: AbortSignal.any([signal, AbortSignal.timeout(10_000)]),
  });
  const body: unknown = await response.json();
  const result = parseRestResponse(body);
  switch (result.type) {
    case "stats":
      if (response.ok) return { kind: "loaded", stats: result.stats };
      break;
    case "error":
      if (result.error.type === "GUEST_STATS_UNAVAILABLE") return { kind: "guest" };
      if (result.error.type === "UNAUTHORIZED") {
        return {
          kind: "error",
          message: "Your session changed. Reload the page to sign in again.",
        };
      }
      break;
  }
  return { kind: "error", message: "Could not load your saved stats. Try again." };
}
