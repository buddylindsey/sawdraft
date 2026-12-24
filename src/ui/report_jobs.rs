//! One bounded worker for immutable report calculations and packet exports.
use crate::{
    application::{ReportCalculations, ReportKey, ReportSource},
    export::PublicationControl,
};
use std::{
    collections::VecDeque,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    sync::{Arc, Condvar, Mutex, Weak},
    time::Duration,
};

pub(super) struct ReportJobs(Arc<Inner>);
struct Inner {
    state: Mutex<State>,
    ready: Condvar,
    #[cfg(test)]
    before_execute: Option<Arc<dyn Fn(u64) + Send + Sync>>,
}
#[derive(Default)]
struct State {
    pending_calculation: Option<Job>,
    pending_export: Option<Job>,
    running: Option<Active>,
    results: VecDeque<ResultItem>,
    closed: bool,
    paused: bool,
    submissions: u64,
}
struct Active {
    generation: u64,
    key: ReportKey,
    export_identity: Option<ExportIdentity>,
    control: PublicationControl,
}
#[derive(Clone, PartialEq, Eq)]
struct ExportIdentity {
    key: ReportKey,
    destination: PathBuf,
    detailed: bool,
}
enum Job {
    Calculate {
        generation: u64,
        key: ReportKey,
        source: ReportSource,
        control: PublicationControl,
    },
    Export {
        generation: u64,
        identity: ExportIdentity,
        source: ReportSource,
        control: PublicationControl,
    },
}
pub(super) enum ResultItem {
    Calculated {
        generation: u64,
        key: ReportKey,
        source: ReportSource,
        result: Result<Arc<ReportCalculations>, String>,
        plywood: Vec<crate::application::PlywoodBuyingDiagnostic>,
    },
    Exported {
        generation: u64,
        key: ReportKey,
        scope_name: String,
        project_name: String,
        paths: Result<Vec<PathBuf>, String>,
    },
    Discarded {
        generation: u64,
        key: ReportKey,
    },
}
impl ReportJobs {
    pub fn new() -> Self {
        Self::new_inner(false)
    }
    #[cfg(test)]
    fn new_paused() -> Self {
        Self::new_inner(true)
    }
    fn new_inner(paused: bool) -> Self {
        Self::start(
            paused,
            #[cfg(test)]
            None,
        )
    }
    #[cfg(test)]
    pub(super) fn with_test_hook(hook: impl Fn(u64) + Send + Sync + 'static) -> Self {
        Self::start(false, Some(Arc::new(hook)))
    }
    fn start(
        paused: bool,
        #[cfg(test)] before_execute: Option<Arc<dyn Fn(u64) + Send + Sync>>,
    ) -> Self {
        let state = State {
            paused,
            ..State::default()
        };
        let inner = Arc::new(Inner {
            state: Mutex::new(state),
            ready: Condvar::new(),
            #[cfg(test)]
            before_execute,
        });
        let weak = Arc::downgrade(&inner);
        std::thread::Builder::new()
            .name("sawdraft-reports".into())
            .spawn(move || worker(weak))
            .expect("start report worker");
        Self(inner)
    }
    #[cfg(test)]
    fn pending_snapshot(&self) -> (Option<ReportKey>, bool) {
        let state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        (
            state
                .pending_calculation
                .as_ref()
                .map(|j| job_key(j).clone()),
            state.pending_export.is_some(),
        )
    }
    pub fn submit_calculation(&self, generation: u64, key: ReportKey, source: ReportSource) -> u64 {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        let active_generation = state.running.as_ref().and_then(|active| {
            (active.export_identity.is_none() && active.key == key).then_some(active.generation)
        });
        if let Some(active_generation) = active_generation {
            if let Some(Job::Calculate {
                generation, key, ..
            }) = state.pending_calculation.take()
            {
                state
                    .results
                    .push_back(ResultItem::Discarded { generation, key });
            }
            return active_generation;
        }
        if let Some(Job::Calculate {
            generation: old,
            key: existing,
            ..
        }) = &state.pending_calculation
            && existing == &key
        {
            return *old;
        }
        let control = PublicationControl::default();
        if let Some(Job::Calculate {
            generation: old_generation,
            key: old_key,
            ..
        }) = state.pending_calculation.replace(Job::Calculate {
            generation,
            key,
            source,
            control,
        }) {
            state.results.push_back(ResultItem::Discarded {
                generation: old_generation,
                key: old_key,
            });
        }
        state.submissions += 1;
        self.0.ready.notify_one();
        generation
    }
    pub fn submit_export(
        &self,
        generation: u64,
        source: ReportSource,
        destination: PathBuf,
        detailed: bool,
    ) -> Result<u64, String> {
        let identity = ExportIdentity {
            key: source.key().clone(),
            destination,
            detailed,
        };
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(active) = &state.running
            && active.export_identity.as_ref() == Some(&identity)
        {
            return Ok(active.generation);
        }
        if let Some(Job::Export {
            generation: old,
            identity: existing,
            ..
        }) = &state.pending_export
            && existing == &identity
        {
            return Ok(*old);
        }
        if state
            .running
            .as_ref()
            .is_some_and(|a| a.export_identity.is_some())
            || state.pending_export.is_some()
        {
            return Err(
                "An export is already running. Wait for it to finish before starting another."
                    .into(),
            );
        }
        state.pending_export = Some(Job::Export {
            generation,
            identity,
            source,
            control: PublicationControl::default(),
        });
        state.submissions += 1;
        self.0.ready.notify_one();
        Ok(generation)
    }
    pub fn cancel_session(&self, session: uuid::Uuid) {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        if state
            .pending_calculation
            .as_ref()
            .is_some_and(|j| job_key(j).session_id == session)
            && let Some(Job::Calculate {
                generation, key, ..
            }) = state.pending_calculation.take()
        {
            state
                .results
                .push_back(ResultItem::Discarded { generation, key });
        }
        if state
            .pending_export
            .as_ref()
            .is_some_and(|j| job_key(j).session_id == session)
            && let Some(Job::Export {
                generation,
                identity,
                source,
                ..
            }) = state.pending_export.take()
        {
            state.results.push_back(ResultItem::Exported {
                generation,
                key: identity.key,
                scope_name: source.scope().name.clone(),
                project_name: source.source_project().name.clone(),
                paths: Err("Export cancelled before publication.".into()),
            });
        }
        if let Some(active) = &state.running
            && active.key.session_id == session
        {
            active.control.cancel();
        }
    }
    pub fn take_results(&self) -> Vec<ResultItem> {
        self.0
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .results
            .drain(..)
            .collect()
    }
    pub fn is_busy(&self) -> bool {
        let s = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        // Keep the GUI's repaint cadence until terminal results have actually
        // been delivered, including a completion racing with the frame's poll.
        s.running.is_some()
            || s.pending_calculation.is_some()
            || s.pending_export.is_some()
            || !s.results.is_empty()
    }
    pub fn export_busy(&self) -> bool {
        let s = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        s.pending_export.is_some()
            || s.running
                .as_ref()
                .is_some_and(|a| a.export_identity.is_some())
    }
    pub fn cancel_export(&self) {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(Job::Export {
            generation,
            identity,
            source,
            ..
        }) = state.pending_export.take()
        {
            state.results.push_back(ResultItem::Exported {
                generation,
                key: identity.key,
                scope_name: source.scope().name.clone(),
                project_name: source.source_project().name.clone(),
                paths: Err("Export cancelled before publication.".into()),
            });
        }
        if let Some(active) = &state.running
            && active.export_identity.is_some()
        {
            active.control.cancel();
        }
    }
    #[cfg(test)]
    pub fn submissions(&self) -> u64 {
        self.0
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .submissions
    }
    #[cfg(test)]
    pub(super) fn wait_until_idle(&self) {
        let state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        let (state, timeout) = self
            .0
            .ready
            .wait_timeout_while(state, Duration::from_secs(15), |s| {
                s.running.is_some() || s.pending_calculation.is_some() || s.pending_export.is_some()
            })
            .unwrap_or_else(|e| e.into_inner());
        assert!(!timeout.timed_out(), "report worker did not become idle");
        drop(state);
    }
}
impl Drop for ReportJobs {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap_or_else(|e| e.into_inner());
        state.closed = true;
        state.pending_calculation = None;
        state.pending_export = None;
        if let Some(active) = &state.running {
            active.control.cancel();
        }
        self.0.ready.notify_all();
    }
}
fn job_key(job: &Job) -> &ReportKey {
    match job {
        Job::Calculate { key, .. } => key,
        Job::Export { identity, .. } => &identity.key,
    }
}
fn job_generation(job: &Job) -> u64 {
    match job {
        Job::Calculate { generation, .. } | Job::Export { generation, .. } => *generation,
    }
}
fn worker(weak: Weak<Inner>) {
    loop {
        let Some(inner) = weak.upgrade() else {
            break;
        };
        let job = {
            let mut state = inner.state.lock().unwrap_or_else(|e| e.into_inner());
            while (state.pending_calculation.is_none() && state.pending_export.is_none()
                || state.paused)
                && !state.closed
                && Arc::strong_count(&inner) > 1
            {
                let (next, _) = inner
                    .ready
                    .wait_timeout(state, Duration::from_millis(100))
                    .unwrap_or_else(|e| e.into_inner());
                state = next;
            }
            if state.closed || Arc::strong_count(&inner) == 1 {
                break;
            }
            let job = state
                .pending_export
                .take()
                .or_else(|| state.pending_calculation.take());
            let Some(job) = job else {
                drop(state);
                drop(inner);
                continue;
            };
            let key = job_key(&job).clone();
            let generation = job_generation(&job);
            let control = match &job {
                Job::Calculate { control, .. } | Job::Export { control, .. } => control.clone(),
            };
            let export_identity = match &job {
                Job::Export { identity, .. } => Some(identity.clone()),
                _ => None,
            };
            state.running = Some(Active {
                generation,
                key,
                export_identity,
                control,
            });
            job
        };
        let calc_failure = match &job {
            Job::Calculate {
                generation,
                key,
                source,
                ..
            } => Some((*generation, key.clone(), source.clone())),
            _ => None,
        };
        let export_failure = match &job {
            Job::Export {
                generation,
                identity,
                source,
                ..
            } => Some((
                *generation,
                identity.clone(),
                source.source_project().name.clone(),
                source.scope().name.clone(),
            )),
            _ => None,
        };
        let result = catch_unwind(AssertUnwindSafe(|| {
            #[cfg(test)]
            if let Some(hook) = &inner.before_execute {
                hook(job_generation(&job));
            }
            execute(job)
        }));
        let mut state = inner.state.lock().unwrap_or_else(|e| e.into_inner());
        state.running = None;
        match result {
            Ok(result) => state.results.push_back(result),
            Err(_) => {
                if let Some((generation, key, source)) = calc_failure {
                    state.results.push_back(ResultItem::Calculated { generation, key, source, plywood: vec![], result: Err("Report worker stopped unexpectedly; retry the request.".into()) });
                } else if let Some((generation, identity, project_name, scope_name)) =
                    export_failure
                {
                    state.results.push_back(ResultItem::Exported {
                        generation,
                        key: identity.key,
                        scope_name,
                        project_name,
                        paths: Err("Report worker stopped unexpectedly; retry the request.".into()),
                    });
                }
            }
        }
        inner.ready.notify_all();
        drop(state);
        drop(inner);
    }
}
fn execute(job: Job) -> ResultItem {
    match job {
        Job::Calculate {
            generation,
            key,
            source,
            control,
        } => {
            let result = control.checkpoint().and_then(|()| {
                let calculations = source.calculations().map(|c| {
                    Arc::new(ReportCalculations {
                        cuts: c.cuts.clone(),
                        estimate: c.estimate.clone(),
                    })
                })?;
                control.checkpoint()?;
                Ok(calculations)
            });
            let plywood = if result.is_ok() {
                source.plywood_buying_diagnostics().unwrap_or_default()
            } else {
                vec![]
            };
            ResultItem::Calculated {
                plywood,
                generation,
                key,
                source,
                result,
            }
        }
        Job::Export {
            generation,
            identity,
            source,
            control,
        } => {
            let project_name = source.source_project().name.clone();
            let scope_name = source.scope().name.clone();
            let paths = match identity.key.purchase_basis {
                crate::application::PurchaseBasis::CombinedAllocation => {
                    crate::export::export_allocation_with_control(
                        &source,
                        &identity.destination,
                        &control,
                    )
                }
                _ => crate::export::export_project_scope_with_control(
                    &source,
                    &identity.destination,
                    identity.detailed,
                    &control,
                ),
            };
            ResultItem::Exported {
                generation,
                key: identity.key,
                scope_name,
                project_name,
                paths,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_queue_discards_superseded_full_request_and_preserves_the_accepted_export() {
        let session = crate::application::Session::new(crate::defaults::demo_project());
        let whole = session.report_source();
        let room = &session.project().rooms[0];
        let scoped = whole
            .with_scope(
                "room",
                &room.id,
                &room.name,
                crate::application::PurchaseBasis::IndependentScope,
            )
            .unwrap();
        let jobs = ReportJobs::new_paused();
        assert_eq!(
            jobs.submit_calculation(1, whole.key().clone(), whole.clone()),
            1
        );
        assert_eq!(
            jobs.submit_calculation(2, scoped.key().clone(), scoped.clone()),
            2
        );
        assert_eq!(jobs.pending_snapshot().0, Some(scoped.key().clone()));
        assert!(jobs.take_results().iter().any(|result| matches!(
            result,
            ResultItem::Discarded { generation: 1, key } if key == whole.key()
        )));

        // UI may revisit Allocation after its whole calculation was superseded.
        assert_eq!(
            jobs.submit_calculation(3, whole.key().clone(), whole.clone()),
            3
        );
        assert_eq!(jobs.pending_snapshot().0, Some(whole.key().clone()));

        let destination =
            std::env::temp_dir().join(format!("queued-packet-{}", uuid::Uuid::new_v4()));
        assert_eq!(
            jobs.submit_export(4, scoped.clone(), destination.clone(), false)
                .unwrap(),
            4
        );
        let other = whole
            .with_scope(
                "project",
                &session.project().id,
                &session.project().name,
                crate::application::PurchaseBasis::IndependentScope,
            )
            .unwrap();
        jobs.submit_calculation(5, other.key().clone(), other);
        assert_eq!(
            jobs.pending_snapshot().0.unwrap().scope_id,
            session.project().id
        );
        assert!(
            jobs.pending_snapshot().1,
            "a calculation cannot overwrite an accepted export"
        );
        assert_eq!(
            jobs.submit_export(6, scoped.clone(), destination.clone(), false)
                .unwrap(),
            4,
            "identical export clicks coalesce"
        );
        assert!(
            jobs.submit_export(7, scoped, destination.with_extension("different"), false)
                .is_err(),
            "different destination is not falsely coalesced"
        );
        jobs.cancel_export();
        assert!(jobs.take_results().iter().any(|result| matches!(
            result,
            ResultItem::Exported { generation: 4, paths: Err(message), .. } if message.contains("cancelled")
        )));
    }
    #[test]
    fn dropping_owner_cancels_active_export_and_releases_worker() {
        let session = crate::application::Session::new(crate::defaults::legacy_project());
        let source = session
            .report_source()
            .with_scope(
                "project",
                &session.project().id,
                "Captured project",
                crate::application::PurchaseBasis::IndependentScope,
            )
            .unwrap();
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let release_rx = Mutex::new(release_rx);
        let jobs = ReportJobs::with_test_hook(move |_| {
            entered_tx.send(()).unwrap();
            let _ = release_rx.lock().unwrap().recv();
        });
        let destination =
            std::env::temp_dir().join(format!("drop-export-{}", uuid::Uuid::new_v4()));
        jobs.submit_export(1, source, destination.clone(), false)
            .unwrap();
        entered_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        let inner = Arc::downgrade(&jobs.0);
        drop(jobs);
        release_tx.send(()).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while inner.strong_count() != 0 {
            assert!(
                std::time::Instant::now() < deadline,
                "worker failed to terminate"
            );
            std::thread::yield_now();
        }
        assert!(!destination.exists());
    }
}
