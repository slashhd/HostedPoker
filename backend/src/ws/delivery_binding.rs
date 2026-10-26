use super::{RoomHandle, RoomIdentity, ownership::OwnerState};
use crate::engine::money::Revision;

#[derive(Debug, Default)]
pub(super) enum Binding {
    #[default]
    Unbound,
    Active(RoomHandle),
    Closing(RoomHandle),
}

pub(super) enum Authority {
    Live,
    Retired(Revision),
    Invalid,
}

impl Binding {
    pub fn matches(&self, identity: RoomIdentity) -> bool {
        match self {
            Self::Active(room) | Self::Closing(room) => room.identity() == identity,
            Self::Unbound => false,
        }
    }

    pub fn authority(&self) -> Authority {
        let room = match self {
            Self::Unbound => return Authority::Live,
            Self::Active(room) | Self::Closing(room) => room,
        };
        if !room.session.is_valid() {
            return Authority::Invalid;
        }
        let Ok(owner) = room.room.owner.lock() else {
            return Authority::Invalid;
        };
        match &owner.state {
            OwnerState::IntentionalClosed { revision } => Authority::Retired(*revision),
            OwnerState::Stopped => Authority::Invalid,
            OwnerState::Lobby(_) | OwnerState::Running { .. } => {
                if owner.seat(room.session.principal().player_id()).is_ok() {
                    Authority::Live
                } else {
                    Authority::Invalid
                }
            }
        }
    }
}
