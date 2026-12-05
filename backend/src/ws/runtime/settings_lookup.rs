use super::{
    RoomService,
    settings_jobs::{self, SettingsJob},
    settings_work::{self, SettingsWork},
};
use crate::{
    protocol::{
        dto::{scalars::CommandId, settings::RoomSettings},
        errors::ProtocolError,
    },
    ws::{
        RoomIdentity,
        codec::actor_error,
        delivery::Delivery,
        settings_input,
        wire_settings::{
            BeginWireSettings, PreparationControl, SettingsPreparationError, SettingsReply,
            WireSettingsJobLease,
        },
    },
};
use std::sync::Arc;
use tokio::sync::oneshot;

pub(in crate::ws) struct WireSettingsIntent {
    pub command: CommandId,
    pub room: RoomIdentity,
    pub settings: RoomSettings,
    pub access: Option<crate::protocol::dto::access::RoomAccessUpdate>,
}

impl RoomService {
    pub(in crate::ws) fn wire_settings(
        &self,
        delivery: &Arc<Delivery>,
        intent: WireSettingsIntent,
    ) -> Result<(), ProtocolError> {
        let member = self.registry.wire_member(&delivery.session, intent.room)?;
        let candidate = settings_candidate(intent.settings, intent.access);
        let state = self
            .state
            .upgrade()
            .ok_or(ProtocolError::RoomUnavailable {})?;
        let finished = {
            let mut state = state.lock().map_err(|_| ProtocolError::Internal {})?;
            settings_jobs::take_finished(&mut state.settings_jobs)
        };
        settings_jobs::join_all(finished).map_err(|_| ProtocolError::Internal {})?;
        let mut state = state.lock().map_err(|_| ProtocolError::Internal {})?;
        if self.slots.is_closed() {
            return Err(ProtocolError::RoomUnavailable {});
        }
        if state.settings_jobs.len() >= 128 {
            return Err(ProtocolError::RateLimited {});
        }
        let (actor, lease) = {
            let entry = state
                .entries
                .iter()
                .find(|entry| entry.matches(&member.member) && !entry.abort.is_finished())
                .ok_or(ProtocolError::RoomUnavailable {})?;
            (
                entry.actor.clone(),
                WireSettingsJobLease::new(
                    Arc::clone(&self.slots),
                    (
                        Arc::clone(&entry.settings_slot)
                            .try_acquire_owned()
                            .map_err(|_| ProtocolError::RateLimited {})?,
                        Arc::clone(&self.registry.jobs)
                            .try_acquire_owned()
                            .map_err(|_| ProtocolError::RateLimited {})?,
                    ),
                ),
            )
        };
        #[cfg(test)]
        let lease = {
            let mut lease = lease;
            lease.probe = state.probe.clone();
            lease
        };
        let lease = Arc::new(lease);
        let mut job = SettingsJob::new(&lease, delivery, member.gate.identity);
        let (sender, receiver) = oneshot::channel();
        let (control, work) = match candidate {
            Ok((settings, access)) if settings.custom.is_some() || access.is_some() => {
                let (control, worker, gate) = PreparationControl::worker();
                job.control = Some(worker);
                (
                    control,
                    Some(SettingsWork {
                        #[cfg(test)]
                        probe: state.probe.clone(),
                        settings,
                        access,
                        runtime: tokio::runtime::Handle::current(),
                        result: sender,
                        gate,
                        lease: Arc::clone(&lease),
                    }),
                )
            }
            Ok((settings, _)) => {
                drop(sender.send(Ok(settings_work::immediate(settings))));
                (PreparationControl::Immediate, None)
            }
            Err(error) => {
                drop(sender.send(Err(error)));
                (PreparationControl::Immediate, None)
            }
        };
        member
            .submit(delivery, || {
                actor.begin_wire_settings(BeginWireSettings {
                    reply: SettingsReply::new(intent.command, &member.member, delivery),
                    receiver,
                    control,
                    lease,
                })
            })
            .map_err(|error| actor_error(&error))?;
        if let Some(work) = work {
            match work.launch() {
                Ok(worker) => job.worker = Some(worker),
                Err(_) => {
                    job.control = None;
                }
            }
        }
        state.settings_jobs.push(job);
        #[cfg(test)]
        if let Some(probe) = &state.probe {
            probe.register();
        }
        drop(state);
        Ok(())
    }
}

fn settings_candidate(
    settings: RoomSettings,
    access: Option<crate::protocol::dto::access::RoomAccessUpdate>,
) -> Result<
    (
        crate::ws::settings::RoomSettings,
        Option<crate::ws::access::AccessUpdate>,
    ),
    SettingsPreparationError,
> {
    let access = access
        .map(crate::ws::access::AccessUpdate::parse)
        .transpose();
    settings_input::convert(settings)
        .map_err(|_| SettingsPreparationError::InvalidSettings)
        .and_then(|settings| access.map(|access| (settings, access)))
}
