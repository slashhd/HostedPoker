use super::{commands::ActorError, game::SeatGrant, settings::RoomSettings};
use std::fmt;

type Factory<Engine> =
    Box<dyn FnOnce(&RoomSettings, &[SeatGrant]) -> Result<Engine, ActorError> + Send + 'static>;

/// Checked replacement plus caller-prepared resources owned by a one-shot factory.
///
/// The factory must cheaply produce a fresh Waiting engine with exactly the supplied grants.
/// Prepare custom solver leases off-runtime before constructing this value.
pub struct PreparedSettings<Engine> {
    settings: RoomSettings,
    factory: Factory<Engine>,
}

impl<Engine> PreparedSettings<Engine> {
    /// Stores the settings and factory without executing it or preparing resources.
    pub fn new(
        settings: RoomSettings,
        factory: impl FnOnce(&RoomSettings, &[SeatGrant]) -> Result<Engine, ActorError> + Send + 'static,
    ) -> Self {
        Self {
            settings,
            factory: Box::new(factory),
        }
    }

    pub(super) fn into_parts(self) -> (RoomSettings, Factory<Engine>) {
        (self.settings, self.factory)
    }
}

impl<Engine> fmt::Debug for PreparedSettings<Engine> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PreparedSettings")
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}
