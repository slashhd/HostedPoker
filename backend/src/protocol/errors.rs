//! Stable sanitized transport errors; engine/storage diagnostics remain internal.

wire_enum!(ProtocolError, "Stable error vocabulary shared by REST and WebSocket responses.", "SCREAMING_SNAKE_CASE", {
    ProtocolMismatch { supported_version: u32 },
    InvalidMessage {}, Unauthorized {}, Forbidden {}, CsrfRejected {}, GuestStatsUnavailable {},
    RoomUnavailable {}, RoomFull {}, InvalidSettings {}, InvalidPassword {},
    CommandIdReused {}, StaleIncarnation {}, StaleHand {}, StaleTurn {}, StaleRevision {},
    IllegalAction {}, InsufficientChips {}, InvalidPaymentSelection {},
    SettlementPending {}, PersistenceFailed {}, RateLimited {}, Internal {},
});

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("protocol request rejected")
    }
}

impl std::error::Error for ProtocolError {}
