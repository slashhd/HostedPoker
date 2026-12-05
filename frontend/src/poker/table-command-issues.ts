import type { ProtocolError } from "../types/generated/protocol";

export type GameIssue =
  | { readonly kind: "rejected"; readonly error: ProtocolError }
  | { readonly kind: "transport"; readonly message: string }
  | { readonly kind: "stale_context" };

export function gameIssueMessage(issue: GameIssue): string {
  switch (issue.kind) {
    case "transport":
      return issue.message;
    case "stale_context":
      return "The turn changed. Check the current actions before trying again.";
    case "rejected":
      switch (issue.error.type) {
        case "STALE_REVISION":
        case "STALE_HAND":
        case "STALE_TURN":
          return "The turn changed. Check the current actions before trying again.";
        case "SETTLEMENT_PENDING":
          return "Wait until the current hand has been saved.";
        case "PERSISTENCE_FAILED":
          return "The current hand still needs to be saved.";
        case "FORBIDDEN":
          return "You cannot take that action from this seat.";
        case "RATE_LIMITED":
          return "The table is busy. Wait a moment and try again.";
        default:
          return "The table rejected the action. Check the current turn and try again.";
      }
  }
}

export function settingsRejection(error: ProtocolError): string {
  switch (error.type) {
    case "INVALID_SETTINGS":
      return "Check the blinds, stack, buy-in limits, seats and chip configuration, then try again.";
    case "FORBIDDEN":
      return "Only the table host can change settings. Check who currently hosts the table.";
    case "ILLEGAL_ACTION":
      return "Settings can only change before the first hand. Keep the current table settings.";
    case "RATE_LIMITED":
      return "Too many requests. Wait a moment before saving settings again.";
    case "ROOM_UNAVAILABLE":
    case "STALE_INCARNATION":
      return "This table is no longer available. Reconnect to check your seat.";
    case "UNAUTHORIZED":
    case "CSRF_REJECTED":
      return "Your session could not be verified. Reload the page before saving settings.";
    case "PROTOCOL_MISMATCH":
    case "INVALID_MESSAGE":
    case "COMMAND_ID_REUSED":
      return "The settings request was rejected. Reload the page before trying again.";
    case "GUEST_STATS_UNAVAILABLE":
    case "ROOM_FULL":
    case "INVALID_PASSWORD":
    case "STALE_HAND":
    case "STALE_TURN":
    case "STALE_REVISION":
    case "INSUFFICIENT_CHIPS":
    case "INVALID_PAYMENT_SELECTION":
    case "SETTLEMENT_PENDING":
    case "PERSISTENCE_FAILED":
    case "INTERNAL":
      return "The server could not save settings. Check the current table settings before trying again.";
    default: {
      const exhaustive: never = error;
      return exhaustive;
    }
  }
}
