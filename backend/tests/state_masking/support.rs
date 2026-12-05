use openholdem_backend::{
    engine::{
        cards::Card,
        chips::{BuyInBounds, ChipConfig, CirculatingCap},
        ids::{HandId, PlayerId, RoomId, TurnId},
        money::{ChipAmount, Counter, Revision},
        nlhe::{
            betting::{Action, ActionRequest, BettingPhase},
            seating::{Availability, SeatIndex, SeatedPlayer},
            state::{HandPreparation, NlheState},
        },
        participants::Participant,
        types::SeatCount,
    },
    protocol::{
        dto::{
            counts,
            settings::{ChipMode, RoomSettings, TurnTimer},
            views::{RoomSnapshot, TurnView},
        },
        nlhe::{SeatMetadata, encode_view},
    },
};
use rand::SeedableRng;
use rand_chacha::ChaCha20Rng;
use serde_json::Value;
use uuid::Uuid;

pub type TestResult = Result<(), Box<dyn std::error::Error>>;

pub fn amount(value: u64) -> ChipAmount {
    ChipAmount::new(value).unwrap_or_else(|error| unreachable!("fixture: {error}"))
}
pub fn seat(index: usize) -> SeatIndex {
    SeatIndex::new(index).unwrap_or_else(|error| unreachable!("fixture: {error}"))
}
pub fn principal(index: usize) -> PlayerId {
    PlayerId::from_uuid(Uuid::from_u128(
        u128::try_from(index).unwrap_or_default() + 100,
    ))
}
pub const fn hand_id(value: u128) -> HandId {
    HandId::from_uuid(Uuid::from_u128(value))
}

pub fn table(count: usize) -> Result<NlheState, Box<dyn std::error::Error>> {
    let config = ChipConfig::automatic(
        BuyInBounds {
            small_blind: amount(1),
            big_blind: amount(2),
            minimum: amount(2),
            starting: amount(100),
            maximum: amount(1000),
        },
        CirculatingCap::new(10000)?,
    )?;
    let mut table = NlheState::new(SeatCount::new(10)?, config, None);
    for index in 0..count {
        table.set_seat(
            seat(index),
            Some(SeatedPlayer::new(
                Participant::new(principal(index), None, amount(100)),
                None,
                Availability::Ready,
            )?),
        )?;
    }
    table.start_hand_with_entropy(
        HandPreparation::new(hand_id(1), &[]),
        &mut ChaCha20Rng::seed_from_u64(1212),
    )?;
    Ok(table)
}

pub fn actor(table: &NlheState) -> Result<PlayerId, Box<dyn std::error::Error>> {
    let hand = table.hand().ok_or("hand")?;
    match hand.betting().phase() {
        BettingPhase::Acting(seat) => Ok(hand.player(seat)?.participant().player_id()),
        BettingPhase::Complete(_) => Err("no actor".into()),
    }
}

pub fn act(table: &mut NlheState, action: Action) -> TestResult {
    table.apply_action(actor(table)?, ActionRequest::new(action))?;
    Ok(())
}

pub fn snapshot(
    table: &NlheState,
    recipient: PlayerId,
) -> Result<RoomSnapshot, Box<dyn std::error::Error>> {
    let metadata: Vec<_> = table
        .seats()
        .iter()
        .flatten()
        .map(|seat| SeatMetadata {
            player_id: seat.participant().player_id(),
            display_name: "Public fixture".into(),
            guest: true,
            connected: true,
        })
        .collect();
    let view = encode_view(table.project_for(recipient)?, &metadata)?;
    Ok(RoomSnapshot {
        access: openholdem_backend::protocol::dto::access::RoomAccess {
            code: "ABCDEFGH".into(),
            hidden: false,
            locked: false,
        },
        room_id: RoomId::from_uuid(Uuid::from_u128(500)).into(),
        incarnation_id: Uuid::from_u128(501).into(),
        revision: Revision::new(1).into(),
        settings: RoomSettings {
            name: "Privacy fixture".into(),
            seats: counts::SeatCount::try_from(10)?,
            small_blind: amount(1).into(),
            big_blind: amount(2).into(),
            starting_stack: amount(100).into(),
            min_buy_in: amount(2).into(),
            max_buy_in: amount(1000).into(),
            timer: TurnTimer::Seconds30 {},
            chip_mode: ChipMode::Automatic {},
            visuals_enabled: true,
        },
        admin_id: principal(0).into(),
        seats: view.seats,
        board: view.board,
        pots: view.pots,
        pot_inventory: view.pot_inventory,
        phase: view.phase,
        hand_id: view.hand_id,
        blinds: view.blinds,
        turn: view.actor.map(|player_id| TurnView {
            player_id,
            turn_id: TurnId::from_uuid(Uuid::from_u128(502)).into(),
            deadline: Counter::new(30000).into(),
        }),
        server_time: Counter::new(0).into(),
        recipient: view.recipient,
        showdown_reveals: view.showdown_reveals,
        settlement: view.settlement,
        last_result: view.last_result,
        result_hold: None,
        movements: vec![],
    })
}

pub fn face(card: Card) -> String {
    let rank = match card.rank().value() {
        10 => 'T',
        11 => 'J',
        12 => 'Q',
        13 => 'K',
        14 => 'A',
        value => char::from(b'0' + value),
    };
    let suit = match card.suit().value() {
        0 => 'c',
        1 => 'd',
        2 => 'h',
        3 => 's',
        _ => unreachable!("suit"),
    };
    format!("{rank}{suit}")
}

pub fn card_strings(value: &Value) -> Vec<String> {
    match value {
        Value::Object(fields) => fields
            .iter()
            .flat_map(|(key, value)| {
                assert!(
                    ![
                        "deck",
                        "seed",
                        "burns",
                        "holes",
                        "holeCards",
                        "pendingOutcome",
                        "canonicalPayload",
                        "payloadHash",
                        "startingStackByPlayer",
                        "userId",
                        "lastActedWager"
                    ]
                    .contains(&key.as_str())
                );
                card_strings(value)
            })
            .collect(),
        Value::Array(values) => values.iter().flat_map(card_strings).collect(),
        Value::String(value) => match value.as_bytes() {
            [rank, suit] if b"23456789TJQKA".contains(rank) && b"cdhs".contains(suit) => {
                vec![value.clone()]
            }
            _ => vec![],
        },
        Value::Null | Value::Bool(_) | Value::Number(_) => vec![],
    }
}

pub fn capture_all(table: &NlheState, reveals: bool) -> TestResult {
    let hand = table.hand().ok_or("hand")?;
    for index in 0..=10 {
        let recipient = principal(index);
        let snapshot = snapshot(table, recipient)?;
        let value = serde_json::to_value(&snapshot)?;
        let mut expected: Vec<_> = hand.deal().board().iter().copied().map(face).collect();
        let own = hand
            .players()
            .iter()
            .find(|player| player.participant().player_id() == recipient)
            .and_then(|player| hand.deal().hole_cards(player.seat()));
        let own: Vec<_> = own.into_iter().flatten().copied().map(face).collect();
        assert_eq!(
            serde_json::to_value(&snapshot.recipient.own_cards)?,
            serde_json::to_value(&own)?
        );
        expected.extend(own);
        if reveals {
            for player in hand.players() {
                match player.status() {
                    openholdem_backend::engine::types::PlayerStatus::Active
                    | openholdem_backend::engine::types::PlayerStatus::AllIn => {
                        expected.extend(
                            hand.deal()
                                .hole_cards(player.seat())
                                .ok_or("holes")?
                                .iter()
                                .copied()
                                .map(face),
                        );
                    }
                    openholdem_backend::engine::types::PlayerStatus::Folded => {}
                }
            }
        }
        let mut actual = card_strings(&value);
        expected.sort();
        actual.sort();
        assert!(
            actual == expected,
            "recursive recipient card entitlement mismatch"
        );
        let is_actor = snapshot
            .turn
            .as_ref()
            .is_some_and(|turn| turn.player_id.0 == recipient);
        assert_eq!(!snapshot.recipient.legal_actions.is_empty(), is_actor);
        let roundtrip_matches = serde_json::from_value::<RoomSnapshot>(value.clone())? == snapshot;
        assert!(roundtrip_matches);
        println!(
            "capture seat={index} phase={} board={} entitled_faces={} legal={} payload={}",
            serde_json::to_value(&snapshot.phase)?
                .get("type")
                .ok_or("phase tag")?,
            hand.deal().board().len(),
            actual.len(),
            snapshot.recipient.legal_actions.len(),
            serde_json::to_string(&value)?
        );
    }
    Ok(())
}
