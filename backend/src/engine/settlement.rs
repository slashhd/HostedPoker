//! Card-free per-participant settlement facts.

use super::{ids::PlayerId, money::ChipAmount};

/// Prepared result, validated as part of a complete pending outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    player_id: PlayerId,
    end_stack: ChipAmount,
    award: ChipAmount,
    refund: ChipAmount,
    showdown_played: bool,
}

impl Settlement {
    /// Records the final stack and positive pot shares, excluding unmatched refunds.
    #[must_use]
    pub const fn new(player_id: PlayerId, end_stack: ChipAmount, award: ChipAmount) -> Self {
        Self {
            player_id,
            end_stack,
            award,
            refund: ChipAmount::ZERO,
            showdown_played: false,
        }
    }

    /// Records unmatched chips returned separately from pot shares.
    #[must_use]
    pub const fn with_refund(self, refund: ChipAmount) -> Self {
        Self { refund, ..self }
    }

    /// Marks a non-folded participant in a contested showdown.
    #[must_use]
    pub const fn at_showdown(self) -> Self {
        Self {
            showdown_played: true,
            ..self
        }
    }

    /// Original participant identity.
    #[must_use]
    pub const fn player_id(self) -> PlayerId {
        self.player_id
    }

    /// Stack after all prepared awards and refunds.
    #[must_use]
    pub const fn end_stack(self) -> ChipAmount {
        self.end_stack
    }

    /// Total positive pot shares, not net profit.
    #[must_use]
    pub const fn award(self) -> ChipAmount {
        self.award
    }

    /// Unmatched contribution returned without counting a win.
    #[must_use]
    pub const fn refund(self) -> ChipAmount {
        self.refund
    }

    /// Whether a positive pot share was received, including ties.
    #[must_use]
    pub const fn won(self) -> bool {
        self.award.value() > 0
    }

    /// Whether the participant reached a contested showdown without folding.
    #[must_use]
    pub const fn showdown_played(self) -> bool {
        self.showdown_played
    }

    /// Whether a positive pot share was received at a contested showdown.
    #[must_use]
    pub const fn showdown_won(self) -> bool {
        self.showdown_played && self.won()
    }
}
