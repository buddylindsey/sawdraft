//! Periodic and immediate persistence of accepted Session state. No history mutation.
use super::{RecoveryCheckpoint, Session, ownership::WriteReservation};
use crate::{model::Project, persistence};
use std::{path::PathBuf, time::Duration};
use uuid::Uuid;

/// Handshake between an untitled worker and the existing discard/Save As path.
/// The mutex protects only flags, never storage work. Whichever side observes
/// both retirement and publication removes the exact snapshot with ownership.
pub(super) struct RecoveryWrite {
    checkpoint: RecoveryCheckpoint,
    state: std::sync::Mutex<RecoveryWriteState>,
}
#[derive(Default)]
struct RecoveryWriteState {
    retired: bool,
    published: bool,
}
impl RecoveryWrite {
    pub(super) fn retire(&self) -> Result<(), String> {
        let published = {
            let mut state = self.state.lock().unwrap();
            state.retired = true;
            state.published
        };
        if published {
            self.cleanup()?;
        }
        Ok(())
    }

    fn cleanup(&self) -> Result<(), String> {
        persistence::remove_recovery(&self.checkpoint.base, &self.checkpoint.project)
    }

    fn retired(&self) -> bool {
        self.state.lock().unwrap().retired
    }

    fn published(&self) -> Result<(), String> {
        let retired = {
            let mut state = self.state.lock().unwrap();
            state.published = true;
            state.retired
        };
        if retired {
            self.cleanup()?;
        }
        Ok(())
    }

    fn publish(
        &self,
        write: impl FnOnce() -> Result<(), String>,
    ) -> Result<Option<String>, String> {
        if self.retired() {
            return Ok(None);
        }
        write()?;
        Ok(self.published().err())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SaveStatus {
    Pending,
    Saving,
    Saved,
    Failed(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Binding {
    session: Uuid,
    destination: Uuid,
}
impl Binding {
    fn of(session: &Session) -> Self {
        Self {
            session: session.identity,
            destination: session.save_binding,
        }
    }
}

/// Owned, Send snapshot. Holding it also retains document ownership and reserves
/// its destination against synchronous saves until completion (or cancellation).
pub struct SaveJob {
    id: Uuid,
    binding: Binding,
    accepted_state: Uuid,
    project: Project,
    path: PathBuf,
    recovery: bool,
    recovery_write: Option<std::sync::Arc<RecoveryWrite>>,
    checkpoint: Option<RecoveryCheckpoint>,
    cleanup_warning: std::sync::Mutex<Option<String>>,
    _reservation: Option<WriteReservation>,
}
impl SaveJob {
    pub fn write(&self) -> Result<(), String> {
        self.write_using(&persistence::save_project)
    }

    fn write_using(
        &self,
        writer: &(dyn Fn(&Project, &std::path::Path) -> Result<(), String> + Send + Sync),
    ) -> Result<(), String> {
        if self.recovery {
            let publication = self.recovery_write.as_ref().unwrap();
            let warning = publication.publish(|| {
                if let Some(parent) = self.path.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
                persistence::save_recovery_checked(&self.project, &self.path, |file| {
                if file.exists() {
                    let actual = persistence::load_project(file)?;
                    let observed = self
                        .checkpoint
                        .as_ref()
                        .is_some_and(|c| c.base == self.path && c.project == actual);
                    if actual.id != self.project.id || (!observed && actual != self.project) {
                        return Err("An existing recovery copy was kept. Use Save As to save your current project to a chosen file.".into());
                    }
                }
                Ok(())
                })?;
                Ok(())
            })?;
            // A transition during I/O cannot leave this snapshot in the shared
            // untitled slot. Cleanup failure is distinct from write failure.
            *self.cleanup_warning.lock().unwrap() = warning;
        } else {
            writer(&self.project, &self.path)?;
            // Cleanup is storage work too. Its failure cannot undo a successful
            // primary publication; retain a separate, visible warning.
            if let Some(checkpoint) = &self.checkpoint {
                *self.cleanup_warning.lock().unwrap() =
                    persistence::remove_recovery(&checkpoint.base, &checkpoint.project).err();
            }
        }
        Ok(())
    }

    #[cfg(feature = "gui")]
    pub(crate) fn write_with(
        &self,
        writer: &(dyn Fn(&Project, &std::path::Path) -> Result<(), String> + Send + Sync),
    ) -> Result<(), String> {
        self.write_using(writer)
    }
}

/// One bounded in-flight snapshot and one actionable failure. A driver survives
/// document replacement; serializing all jobs also serializes each destination.
#[derive(Default)]
pub struct Autosave {
    last_tick: Duration,
    last_recovery_tick: Duration,
    recovered_state: Option<(Binding, Uuid)>,
    in_flight: Option<(Uuid, Binding, PathBuf)>,
    failure: Option<(Binding, String)>,
}
impl Autosave {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn status(&self, session: &Session) -> SaveStatus {
        let binding = Binding::of(session);
        // A reopened Session can be clean while an older snapshot still has
        // permission to overwrite its primary. Wait for completion to reconcile it.
        if let Some((_, active, path)) = &self.in_flight
            && (*active == binding || session.path.as_ref() == Some(path))
        {
            return SaveStatus::Saving;
        }
        if let Some((failed, error)) = &self.failure
            && *failed == binding
            && session.dirty
        {
            return SaveStatus::Failed(error.clone());
        }
        if session.dirty {
            SaveStatus::Pending
        } else {
            SaveStatus::Saved
        }
    }

    pub fn check(&mut self, session: &Session, now: Duration) -> Option<SaveJob> {
        if now.saturating_sub(self.last_tick) < Duration::from_secs(1) {
            return None;
        }
        // Fixed periods, independent of edit activity. Missed periods coalesce.
        self.last_tick = Duration::from_secs(now.as_secs());
        if matches!(self.status(session), SaveStatus::Failed(_)) {
            return None;
        }
        if session.path.is_none() {
            if now.saturating_sub(self.last_recovery_tick) < Duration::from_secs(30) {
                return None;
            }
            self.last_recovery_tick = now;
            if self.recovered_state == Some((Binding::of(session), session.accepted_state)) {
                return None;
            }
        }
        self.capture(session)
    }

    pub fn retry(&mut self, session: &Session) -> Option<SaveJob> {
        self.capture(session)
    }

    /// Request/pump immediate persistence without waiting for a periodic tick.
    /// Dispatch the returned job on the worker and deliver it through `complete`,
    /// then pump again to capture any newer accepted state. `None` is not proof
    /// of settlement: use `status`, and explicitly `retry` an actionable failure.
    /// Jobs retain their destination reservation until completion; this method
    /// neither waits for storage nor starts a second in-flight write.
    /// Untitled recovery retains its existing semantics: it does not mark saved.
    pub fn flush(&mut self, session: &Session) -> Option<SaveJob> {
        if matches!(self.status(session), SaveStatus::Failed(_))
            || (session.path.is_none()
                && self.recovered_state == Some((Binding::of(session), session.accepted_state)))
        {
            return None;
        }
        self.capture(session)
    }

    fn capture(&mut self, session: &Session) -> Option<SaveJob> {
        if !session.dirty || self.in_flight.is_some() {
            return None;
        }
        let recovery = session.path.is_none();
        let path = session.recovery_base();
        let binding = Binding::of(session);
        // Named GUI documents already own a canonical destination. Reuse it
        // without metadata/canonicalization on the interactive capture path.
        let reservation = if recovery {
            None
        } else {
            let ownership = match &session.ownership {
                Some(owned) if owned.target == path => Ok(owned.clone()),
                _ => session.acquire_ownership(&path),
            };
            match ownership.and_then(|o| o.begin_write()) {
                Ok(reservation) => Some(reservation),
                Err(error) => {
                    self.failure = Some((binding, error));
                    return None;
                }
            }
        };
        let project = session.project.clone();
        let recovery_write = recovery.then(|| {
            let write = std::sync::Arc::new(RecoveryWrite {
                checkpoint: RecoveryCheckpoint {
                    base: path.clone(),
                    project: project.clone(),
                },
                state: Default::default(),
            });
            *session.recovery_write.lock().unwrap() = Some(write.clone());
            write
        });
        let job = SaveJob {
            id: Uuid::new_v4(),
            binding,
            accepted_state: session.accepted_state,
            project,
            path,
            recovery,
            recovery_write,
            checkpoint: session
                .checkpoint
                .as_ref()
                .filter(|c| c.project.id == session.project.id)
                .cloned(),
            cleanup_warning: std::sync::Mutex::new(None),
            _reservation: reservation,
        };
        self.failure = None;
        self.in_flight = Some((job.id, binding, job.path.clone()));
        Some(job)
    }

    pub fn complete(&mut self, session: &mut Session, job: SaveJob, result: Result<(), String>) {
        if !self
            .in_flight
            .as_ref()
            .is_some_and(|(id, binding, _)| *id == job.id && *binding == job.binding)
        {
            return;
        }
        self.in_flight = None;
        if let Some(write) = &job.recovery_write
            && write.retired()
        {
            // The worker already reconciled late publication. Do not attach an
            // obsolete checkpoint or acknowledge this state on the new binding.
            if let Some(warning) = job.cleanup_warning.into_inner().unwrap() {
                session.save_warning = Some(warning);
            }
            return;
        }
        if job.binding != Binding::of(session) {
            // Reopening a destination can read the primary before the old worker
            // publishes. Preserve that newly accepted document on a later tick.
            if result.is_ok()
                && session.path.as_ref() == Some(&job.path)
                && session.project != job.project
            {
                session.mark_changed();
            }
            return;
        }
        match result {
            Ok(()) => {
                self.failure = None;
                if job.recovery {
                    self.recovered_state = Some((job.binding, job.accepted_state));
                    session.checkpoint = Some(RecoveryCheckpoint {
                        base: job.path.clone(),
                        project: job.project.clone(),
                    });
                    return;
                }
                session.save_warning = job.cleanup_warning.into_inner().unwrap();
                if session.save_warning.is_none()
                    && job.checkpoint.as_ref().is_some_and(|old| {
                        session.checkpoint.as_ref().is_some_and(|current| {
                            current.base == old.base && current.project == old.project
                        })
                    })
                {
                    session.checkpoint = None;
                }
                if session.accepted_state == job.accepted_state {
                    session.dirty = false;
                }
            }
            Err(error) => self.failure = Some((job.binding, error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, mpsc};

    #[test]
    fn recovery_retired_during_publication_cleans_only_its_exact_snapshot() {
        for external in [false, true] {
            let dir = std::env::temp_dir().join(format!("recovery-handshake-{}", Uuid::new_v4()));
            std::fs::create_dir(&dir).unwrap();
            let base = dir.join("untitled.json");
            let project = crate::defaults::empty_project();
            let publication = Arc::new(RecoveryWrite {
                checkpoint: RecoveryCheckpoint {
                    base: base.clone(),
                    project: project.clone(),
                },
                state: Default::default(),
            });
            let (started, ready) = mpsc::channel();
            let (resume, delayed) = mpsc::channel();
            let worker = publication.clone();
            let snapshot = project.clone();
            let target = base.clone();
            let handle = std::thread::spawn(move || {
                worker.publish(|| {
                    started.send(()).unwrap();
                    delayed.recv().unwrap();
                    persistence::save_recovery(&snapshot, &target)?;
                    if external {
                        let mut replacement = snapshot;
                        replacement.name = "External replacement".into();
                        persistence::save_recovery(&replacement, &target)?;
                    }
                    Ok(())
                })
            });
            ready.recv_timeout(Duration::from_secs(5)).unwrap();
            // Returns without waiting for the deliberately blocked storage.
            publication.retire().unwrap();
            resume.send(()).unwrap();
            let warning = handle.join().unwrap().unwrap();
            let file = persistence::recovery_path(&base);
            if external {
                assert!(warning.unwrap().contains("changed and was kept"));
                assert_eq!(
                    persistence::load_project(&file).unwrap().name,
                    "External replacement"
                );
            } else {
                assert!(warning.is_none());
                assert!(!file.exists());
            }
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
