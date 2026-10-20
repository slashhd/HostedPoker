//! Bounded multipart discovery vocabulary; HTTP continues to use `LobbySnapshot`.
use super::{
    counts::{LobbyPartCount, LobbyPartIndex, LobbyRoomCount},
    scalars::Revision,
    views::RoomSummary,
};

/// One bounded fragment of a complete immutable lobby revision.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
    ts_rs::TS,
)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LobbyPart {
    /// Revision shared by every part in this set.
    pub revision: Revision,
    /// Zero-based position in the set.
    pub part_index: LobbyPartIndex,
    /// Number of parts, including one part for an empty lobby.
    pub part_count: LobbyPartCount,
    /// Number of rooms across the complete set.
    pub total_rooms: LobbyRoomCount,
    /// Ordered public summaries in this fragment.
    #[schemars(length(max = 128))]
    #[serde(deserialize_with = "rooms")]
    pub rooms: Vec<RoomSummary>,
}

fn rooms<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Vec<RoomSummary>, D::Error> {
    struct Rooms;
    impl<'de> serde::de::Visitor<'de> for Rooms {
        type Value = Vec<RoomSummary>;
        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("at most 128 public rooms")
        }
        fn visit_seq<A: serde::de::SeqAccess<'de>>(
            self,
            mut sequence: A,
        ) -> Result<Self::Value, A::Error> {
            let mut rooms = Vec::new();
            while let Some(room) = sequence.next_element()? {
                if rooms.len() == 128 {
                    return Err(serde::de::Error::custom("lobby room count exceeds 128"));
                }
                rooms.push(room);
            }
            Ok(rooms)
        }
    }
    deserializer.deserialize_seq(Rooms)
}
