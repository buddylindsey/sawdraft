//! Transient document preflight. Persistence remains owned by Session/autosave.
#[cfg(feature = "gui")]
use super::{Session, autosave::SaveStatus};
#[cfg(feature = "gui")]
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionCommand {
    Leave,
    SaveAs,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum TransitionOutcome {
    #[default]
    Idle,
    BlockedInput,
    ReviewRequired,
    Saving,
    Failed(String),
    NeedsName,
    Ready,
    Cancelled,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransitionIntent {
    pub id: Uuid,
    pub session_id: Uuid,
    pub command: TransitionCommand,
}

#[cfg(feature = "gui")]
#[derive(Default)]
pub(crate) struct TransitionCoordinator {
    pub intent: Option<TransitionIntent>,
    pub destination: Option<PathBuf>,
    pub outcome: TransitionOutcome,
    pub submit: bool,
    // Editor cleanup is not a deliberate resolution of rejected input.
    pub unresolved_inputs: std::collections::BTreeSet<(String, String)>,
    // Input/review outcomes must not authorize retrying a failed destination.
    pub destination_failure: Option<String>,
}
#[cfg(feature = "gui")]
impl TransitionCoordinator {
    pub fn synchronize(&mut self, session: &Session) {
        if self
            .intent
            .as_ref()
            .is_some_and(|i| i.session_id != session.instance_id())
        {
            *self = Self::default();
        }
    }
    pub fn request(&mut self, session: &Session, command: TransitionCommand) {
        self.synchronize(session);
        if self.intent.is_none() {
            self.intent = Some(TransitionIntent {
                id: Uuid::new_v4(),
                session_id: session.instance_id(),
                command,
            });
            self.outcome = TransitionOutcome::Idle;
        }
        self.submit = true;
    }
    pub fn cancel(&mut self) {
        *self = Self {
            outcome: TransitionOutcome::Cancelled,
            ..Self::default()
        };
    }
    pub fn settle_leave(&mut self, session: &Session, status: SaveStatus) {
        self.outcome = if session.path.is_none() && session.dirty {
            TransitionOutcome::NeedsName
        } else {
            match status {
                SaveStatus::Pending | SaveStatus::Saving => TransitionOutcome::Saving,
                SaveStatus::Saved => TransitionOutcome::Ready,
                SaveStatus::Failed(error) => TransitionOutcome::Failed(error),
            }
        };
    }
}
