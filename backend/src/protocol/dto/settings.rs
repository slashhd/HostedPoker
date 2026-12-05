//! Room configuration intent; admission validates cross-field business rules.

use super::{
    counts::{ChipCount, SeatCount},
    scalars::ChipAmount,
};

wire_struct!(ChipSelection, "An exact numeric denomination count, not a stack authority.", {
    denomination: ChipAmount, count: ChipCount,
});
wire_enum!(ChipMode, "Numeric mode has no inventory; custom mode keeps exact admission counts.", {
    Numeric {}, Automatic {}, Custom { starting_inventory: Vec<ChipSelection> },
});
wire_enum!(TurnTimer, "Offered server turn timer durations.", {
    Seconds15 {}, Seconds30 {}, Seconds60 {}, Custom { seconds: u32 },
});
wire_struct!(RoomSettings, "Public settings, never an admission password or hash.", {
    name: String, seats: SeatCount, small_blind: ChipAmount, big_blind: ChipAmount,
    starting_stack: ChipAmount, min_buy_in: ChipAmount, max_buy_in: ChipAmount,
    timer: TurnTimer, chip_mode: ChipMode, visuals_enabled: bool,
});
