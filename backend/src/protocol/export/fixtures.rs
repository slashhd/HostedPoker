use crate::{
    engine::{ids, money},
    protocol::{
        dto::{
            counts::{ChipCount, SeatCount, SeatIndex, V1},
            rest::{LifetimeStats, RestResponse, SessionIdentity},
            scalars::{ChipAmount, Counter, NetDelta, Revision, UnixMillis},
            settings::{ChipMode, ChipSelection, RoomSettings, TurnTimer},
            views::{
                BlindSeats, CommittedResult, LegalAction, LobbySnapshot, Phase, PlayerResult,
                PotView, RecipientView, RoomSnapshot, SeatStatus, SeatView, SettlementStatus,
                ShowdownReveal, TurnView, VisibleCard,
            },
        },
        errors::ProtocolError,
        events::{ChangeKind, CommandStatus, ServerMessage},
    },
};

use super::{ExportError, Fixtures};

mod requests;

/// Builds safe Rust values before serialization, including integers beyond JS precision.
/// # Errors
/// Returns a failure if a built-in scalar fixture violates its checked domain.
#[expect(
    clippy::too_many_lines,
    reason = "Explicit typed response fixture data keeps every serialized field visible for review"
)]
pub fn fixtures() -> Result<Fixtures, ExportError> {
    let player = ids::PlayerId::from_uuid(uuid::Uuid::from_u128(1)).into();
    let room_id = ids::RoomId::from_uuid(uuid::Uuid::from_u128(2)).into();
    let incarnation_id = uuid::Uuid::from_u128(3).into();
    let hand_id = ids::HandId::from_uuid(uuid::Uuid::from_u128(4)).into();
    let turn_id = ids::TurnId::from_uuid(uuid::Uuid::from_u128(5)).into();
    let command_id = ids::CommandId::from_uuid(uuid::Uuid::from_u128(6)).into();
    let amount = ChipAmount(money::ChipAmount::new(9_007_199_254_740_993)?);
    let zero = ChipAmount(money::ChipAmount::ZERO);
    let ten: ChipAmount = money::ChipAmount::new(10)?.into();
    let revision = Revision(money::Revision::new(u64::MAX));
    let server_time = UnixMillis(money::Counter::new(1_800_000_000_000));
    let settings = RoomSettings {
        name: "Contract fixture".into(),
        seats: SeatCount::try_from(6)?,
        small_blind: money::ChipAmount::new(10)?.into(),
        big_blind: money::ChipAmount::new(20)?.into(),
        starting_stack: money::ChipAmount::new(2000)?.into(),
        min_buy_in: money::ChipAmount::new(1000)?.into(),
        max_buy_in: money::ChipAmount::new(10000)?.into(),
        timer: TurnTimer::Seconds30 {},
        chip_mode: ChipMode::Automatic {},
        visuals_enabled: true,
    };
    let cards = vec![
        VisibleCard::try_from(String::from("As"))?,
        VisibleCard::try_from(String::from("Kh"))?,
    ];
    let selection = vec![ChipSelection {
        denomination: money::ChipAmount::new(1)?.into(),
        count: ChipCount::try_from(20)?,
    }];
    let snapshot = RoomSnapshot {
        access: crate::protocol::dto::access::RoomAccess {
            code: "ABCD2345".into(),
            hidden: false,
            locked: false,
        },
        room_id,
        incarnation_id,
        revision,
        settings: settings.clone(),
        admin_id: player,
        seats: vec![SeatView {
            player_id: player,
            seat_index: SeatIndex::try_from(0)?,
            display_name: "Fixture".into(),
            guest: true,
            connected: true,
            status: SeatStatus::Active {},
            stack: amount,
            street_commitment: ten,
            hand_commitment: ten,
            inventory: Some(selection),
        }],
        board: vec![],
        pots: vec![PotView {
            amount: ten,
            eligible_player_ids: vec![player],
        }],
        pot_inventory: Some(vec![ChipSelection {
            denomination: money::ChipAmount::new(5)?.into(),
            count: ChipCount::try_from(2)?,
        }]),
        phase: Phase::Preflop {},
        hand_id: Some(hand_id),
        blinds: Some(BlindSeats {
            small: SeatIndex::try_from(0)?,
            big: SeatIndex::try_from(1)?,
        }),
        turn: Some(TurnView {
            turn_id,
            player_id: player,
            deadline: server_time,
        }),
        server_time,
        recipient: RecipientView {
            player_id: player,
            own_cards: cards.clone(),
            legal_actions: vec![LegalAction::Raise {
                minimum_to_amount: money::ChipAmount::new(40)?.into(),
                maximum_to_amount: amount,
            }],
        },
        showdown_reveals: vec![],
        settlement: SettlementStatus::None {},
        last_result: None,
        result_hold: None,
        movements: vec![],
    };
    let lobby = LobbySnapshot {
        revision,
        rooms: vec![],
    };
    let (client, rest_request) = requests::fixtures(settings)?;
    let part = crate::protocol::dto::lobby::LobbyPart {
        revision,
        part_index: 0.try_into()?,
        part_count: 1.try_into()?,
        total_rooms: 0.try_into()?,
        rooms: vec![],
    };
    let mut server = vec![
        ServerMessage::Welcome {
            protocol_version: V1,
            player_id: player,
            server_time,
        },
        ServerMessage::LobbySnapshot {
            protocol_version: V1,
            part: part.clone(),
        },
        ServerMessage::LobbyUpdated {
            protocol_version: V1,
            part,
        },
        ServerMessage::RoomSnapshot {
            protocol_version: V1,
            snapshot: snapshot.clone(),
        },
        ServerMessage::RoomUpdated {
            protocol_version: V1,
            change_kind: ChangeKind::StateChanged,
            snapshot: snapshot.clone(),
        },
        ServerMessage::CommandResult {
            protocol_version: V1,
            command_id,
            revision,
            status: CommandStatus::Accepted {},
        },
        ServerMessage::CommandResult {
            protocol_version: V1,
            command_id,
            revision,
            status: CommandStatus::Rejected {
                error: ProtocolError::StaleTurn {},
            },
        },
        ServerMessage::RoomClosed {
            protocol_version: V1,
            room_id,
            incarnation_id,
            revision,
        },
        ServerMessage::Error {
            protocol_version: V1,
            error: ProtocolError::ProtocolMismatch {
                supported_version: 1,
            },
        },
    ];
    let completed = RoomSnapshot {
        phase: Phase::ResultDisplay {},
        pot_inventory: None,
        turn: None,
        settlement: SettlementStatus::Committed { hand_id },
        result_hold: Some(crate::protocol::dto::views::ResultHoldView {
            hand_id,
            deadline: server_time,
            required_votes: 1.try_into()?,
            voted_player_ids: vec![],
            can_vote: true,
        }),
        showdown_reveals: vec![ShowdownReveal {
            player_id: player,
            cards,
            category: crate::protocol::dto::views::HandCategory::Pair {},
        }],
        last_result: Some(CommittedResult {
            hand_id,
            players: vec![PlayerResult {
                player_id: player,
                end_stack: amount,
                net: NetDelta(money::NetDelta::new(-9_007_199_254_740_993)?),
                award: zero,
                unmatched_refund: zero,
            }],
        }),
        ..snapshot.clone()
    };
    server.push(ServerMessage::RoomUpdated {
        protocol_version: V1,
        change_kind: ChangeKind::HandCompleted,
        snapshot: completed,
    });
    server.push(ServerMessage::RoomUpdated {
        protocol_version: V1,
        change_kind: ChangeKind::HandStarted,
        snapshot,
    });
    Ok(Fixtures {
        client,
        server,
        rest_request,
        rest_response: vec![
            RestResponse::Session {
                protocol_version: V1,
                identity: SessionIdentity::Guest {
                    player_id: player,
                    display_name: "Guest-fixture".into(),
                },
                csrf_token: "fixture-only".into(),
            },
            RestResponse::Stats {
                protocol_version: V1,
                stats: LifetimeStats {
                    hands_played: Counter(money::Counter::new(u64::MAX)),
                    hands_won: Counter(money::Counter::new(0)),
                    showdowns_played: Counter(money::Counter::new(1)),
                    showdowns_won: Counter(money::Counter::new(0)),
                    chips_won: Counter(money::Counter::new(9_007_199_254_740_993)),
                    chips_lost: Counter(money::Counter::new(0)),
                    biggest_win: Counter(money::Counter::new(9_007_199_254_740_993)),
                    biggest_loss: Counter(money::Counter::new(0)),
                },
            },
            RestResponse::Rooms {
                protocol_version: V1,
                snapshot: lobby,
            },
            RestResponse::JoinedRoom {
                protocol_version: V1,
                room_id,
                incarnation_id,
            },
            RestResponse::LoggedOut {
                protocol_version: V1,
            },
            RestResponse::Error {
                protocol_version: V1,
                error: ProtocolError::Unauthorized {},
            },
            RestResponse::Error {
                protocol_version: V1,
                error: ProtocolError::GuestStatsUnavailable {},
            },
        ],
    })
}
