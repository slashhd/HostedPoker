use super::{
    RoomIdentity,
    ingress::{MemberIngress, MembershipIdentity},
    ownership::OwnerState,
};
use crate::engine::money::Revision;

#[derive(Debug, Default)]
pub(super) enum Binding {
    #[default]
    Unbound,
    Active(MemberIngress),
    Closing(MemberIngress),
    Retiring(MemberIngress),
    Retired(MembershipIdentity),
}

pub(super) enum BindingKey {
    Room(RoomIdentity),
    Membership(MembershipIdentity),
}

impl From<RoomIdentity> for BindingKey {
    fn from(identity: RoomIdentity) -> Self {
        Self::Room(identity)
    }
}

impl From<MembershipIdentity> for BindingKey {
    fn from(identity: MembershipIdentity) -> Self {
        Self::Membership(identity)
    }
}

pub(super) enum Authority {
    Live,
    Retired(Revision),
    Draining,
    Invalid,
}

impl Binding {
    pub fn matches(&self, identity: impl Into<BindingKey>) -> bool {
        match self {
            Self::Active(room) | Self::Closing(room) | Self::Retiring(room) => {
                match identity.into() {
                    BindingKey::Room(identity) => room.member.identity() == identity,
                    BindingKey::Membership(identity) => room.gate.identity == identity,
                }
            }
            Self::Unbound | Self::Retired(_) => false,
        }
    }

    pub const fn membership(&self) -> Option<&std::sync::Arc<super::ingress::IngressGate>> {
        match self {
            Self::Active(room) | Self::Closing(room) | Self::Retiring(room) => Some(&room.gate),
            Self::Unbound | Self::Retired(_) => None,
        }
    }

    pub fn authority(&self) -> Authority {
        let room = match self {
            Self::Unbound => return Authority::Live,
            Self::Retired(_) => return Authority::Draining,
            Self::Active(room) | Self::Closing(room) | Self::Retiring(room) => room,
        };
        if !room.member.session.is_valid() {
            return Authority::Invalid;
        }
        let Ok(owner) = room.member.room.owner.lock() else {
            return Authority::Invalid;
        };
        match &owner.state {
            OwnerState::IntentionalClosed { revision } => Authority::Retired(*revision),
            OwnerState::Stopped => Authority::Invalid,
            OwnerState::Lobby(_) | OwnerState::Running { .. } => {
                if owner
                    .ingress(room.gate.identity.player)
                    .is_ok_and(|gate| gate.identity == room.gate.identity)
                {
                    Authority::Live
                } else {
                    Authority::Invalid
                }
            }
        }
    }
}
