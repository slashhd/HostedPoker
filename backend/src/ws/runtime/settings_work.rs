use super::super::{
    PreparedSettings,
    nlhe::NlheGame,
    settings::RoomSettings,
    wire_settings::{
        PreparedSettingsResult, SettingsPreparationError, WireSettingsJobLease, WorkerGate,
    },
};
use crate::chip_service::{ChipServiceError, SolverWork};
use std::sync::Arc;
use tokio::sync::oneshot;

pub(super) struct SettingsWork {
    #[cfg(test)]
    pub probe: Option<Arc<super::settings_test_probe::Probe>>,
    pub settings: RoomSettings,
    pub access: Option<crate::ws::access::AccessUpdate>,
    pub runtime: tokio::runtime::Handle,
    pub result: oneshot::Sender<PreparedSettingsResult<NlheGame>>,
    pub gate: WorkerGate,
    pub lease: Arc<WireSettingsJobLease>,
}

impl SettingsWork {
    pub fn launch(self) -> std::io::Result<std::thread::JoinHandle<()>> {
        #[cfg(test)]
        if self
            .probe
            .as_ref()
            .is_some_and(|probe| probe.fault == super::settings_test_probe::Fault::Start)
        {
            return Err(std::io::Error::other(
                "injected settings worker start failure",
            ));
        }
        std::thread::Builder::new()
            .name("wire-settings".to_owned())
            .spawn(move || {
                #[cfg(test)]
                let _finished = self
                    .probe
                    .as_ref()
                    .map(|probe| super::settings_test_probe::Finished(Arc::clone(probe)));
                self.run();
            })
    }

    pub fn run(self) {
        #[cfg(test)]
        if let Some(probe) = &self.probe {
            probe.hold(super::settings_test_probe::Stage::BeforeGate);
        }
        if !self.gate.wait() || self.lease.startup.is_closed() {
            return;
        }
        #[cfg(test)]
        if let Some(probe) = &self.probe {
            probe
                .started
                .store(true, std::sync::atomic::Ordering::Release);
        }
        let access = match self.access {
            Some(access) => self.runtime.block_on(access.prepare()).map(Some),
            None => Ok(None),
        };
        let result = access.and_then(|access| {
            prepare(
                self.settings,
                #[cfg(test)]
                self.probe.as_deref(),
            )
            .map(|prepared| prepared.with_access(access))
        });
        #[cfg(test)]
        if self
            .probe
            .as_ref()
            .is_some_and(|probe| probe.fault == super::settings_test_probe::Fault::SenderLoss)
        {
            return;
        }
        drop(self.result.send(result));
        #[cfg(test)]
        if let Some(probe) = &self.probe {
            probe.hold(super::settings_test_probe::Stage::AfterSend);
        }
    }
}

pub(super) fn immediate(settings: RoomSettings) -> PreparedSettings<NlheGame> {
    PreparedSettings::new(settings, |settings, grants| {
        NlheGame::new(settings, grants, None)
    })
}

fn prepare(
    settings: RoomSettings,
    #[cfg(test)] probe: Option<&super::settings_test_probe::Probe>,
) -> PreparedSettingsResult<NlheGame> {
    if settings.custom.is_none() {
        return Ok(immediate(settings));
    }
    let work = SolverWork::acquire().map_err(|error| classify(&error))?;
    #[cfg(test)]
    if let Some(probe) = probe {
        use super::settings_test_probe::{Fault, Stage};
        probe.hold(Stage::Solver);
        match probe.fault {
            Fault::None | Fault::Start | Fault::SenderLoss => {}
            Fault::Failure => return Err(SettingsPreparationError::InvalidSettings),
            Fault::Panic => panic!("injected wire settings worker panic"),
        }
    }
    let denominations = settings
        .custom
        .as_ref()
        .ok_or(SettingsPreparationError::Internal)?;
    let solver = work
        .prepare(denominations)
        .map_err(|error| classify(&error))?;
    drop(work);
    Ok(PreparedSettings::new(settings, move |settings, grants| {
        NlheGame::new(settings, grants, Some(solver))
    }))
}

const fn classify(error: &ChipServiceError) -> SettingsPreparationError {
    match error {
        ChipServiceError::Busy => SettingsPreparationError::Busy,
        ChipServiceError::Chip(_) => SettingsPreparationError::InvalidSettings,
        ChipServiceError::Poisoned | ChipServiceError::Worker(_) => {
            SettingsPreparationError::Internal
        }
    }
}
