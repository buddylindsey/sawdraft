use super::*;
use crate::application::{
    autosave::SaveStatus,
    transitions::{TransitionCommand, TransitionIntent, TransitionOutcome},
};
use input_fields::InputSubmission;

impl DesignerApp {
    /// Preserve the editor and its validation feedback until the user resolves it.
    pub(super) fn transition_input_pending(&self) -> bool {
        self.pending_transition().is_some() && !self.transition.unresolved_inputs.is_empty()
    }

    /// Queue submission while the normal editor can still validate its candidate.
    pub fn request_transition(&mut self, command: TransitionCommand) {
        self.transition.request(&self.session, command);
    }
    pub fn pending_transition(&self) -> Option<TransitionIntent> {
        self.transition
            .intent
            .clone()
            .filter(|i| i.session_id == self.session.instance_id())
    }
    pub fn transition_outcome(&self) -> TransitionOutcome {
        if self.transition.intent.is_some() && self.pending_transition().is_none() {
            TransitionOutcome::Idle
        } else {
            self.transition.outcome.clone()
        }
    }
    pub fn cancel_transition(&mut self) {
        self.transition.cancel();
        self.pending_open = None;
        self.pending_new = None;
        self.creation.cancel();
        self.pending_close = None;
        self.pending_quit = None;
    }
    pub fn take_ready_transition(&mut self) -> Option<TransitionIntent> {
        self.transition.synchronize(&self.session);
        if self.transition.outcome != TransitionOutcome::Ready
            || self.transition.intent.as_ref()?.command != TransitionCommand::Leave
            || self.input_submission_outcome() != InputSubmission::Ready
            || self.autosave.status(&self.session) != SaveStatus::Saved
        {
            return None;
        }
        let intent = self.transition.intent.take();
        self.transition = Default::default();
        intent
    }
    pub(super) fn begin_save_as(&mut self, choice: Option<PathBuf>) -> bool {
        self.transition.synchronize(&self.session);
        let Some(path) = choice else {
            self.cancel_transition();
            self.status = "Save cancelled. Your design is still open.".into();
            return false;
        };
        // An explicit rescue/naming choice supersedes a failed or unnamed leave.
        if self
            .transition
            .intent
            .as_ref()
            .is_some_and(|i| i.command == TransitionCommand::Leave)
        {
            if matches!(
                self.transition.outcome,
                TransitionOutcome::Failed(_) | TransitionOutcome::NeedsName
            ) {
                self.cancel_transition();
                self.transition = Default::default();
            } else {
                return false;
            }
        }
        self.request_transition(TransitionCommand::SaveAs);
        if self.transition.destination.is_none() || self.transition.destination_failure.is_some() {
            self.transition.destination = Some(path);
            self.transition.destination_failure = None;
        }
        self.resolve_transition_inputs() && self.publish_ready_copy()
    }
    pub(super) fn resolve_transition_inputs(&mut self) -> bool {
        // Review has display priority, but must not erase another field's rejected
        // input when the first submission also creates a proposal.
        self.transition.unresolved_inputs.extend(
            self.field_errors
                .keys()
                .chain(self.dirty_fields.iter())
                .map(|key| (self.input_entity.clone(), key.clone())),
        );
        match self.input_submission_outcome() {
            InputSubmission::Invalid => {
                self.transition.outcome = TransitionOutcome::BlockedInput;
            }
            InputSubmission::ReviewRequired => {
                self.transition.outcome = TransitionOutcome::ReviewRequired
            }
            InputSubmission::Ready => {
                if self.transition.unresolved_inputs.is_empty() {
                    return true;
                }
                self.transition.outcome = TransitionOutcome::BlockedInput;
            }
        }
        false
    }
    fn publish_ready_copy(&mut self) -> bool {
        let Some(path) = self.transition.destination.clone() else {
            self.transition.outcome = TransitionOutcome::NeedsName;
            return false;
        };
        match self.autosave.reserves_target(&path) {
            Ok(true) => {
                self.transition.outcome = TransitionOutcome::Saving;
                return false;
            }
            Err(error) => {
                self.transition.destination_failure = Some(error.clone());
                self.transition.outcome = TransitionOutcome::Failed(error);
                return false;
            }
            Ok(false) => {}
        }
        if self.publish_transition_copy(path) {
            self.transition = Default::default();
            true
        } else {
            self.transition.destination_failure = Some(self.status.clone());
            self.transition.outcome = TransitionOutcome::Failed(self.status.clone());
            false
        }
    }
    pub(super) fn begin_quit_transition(&mut self) {
        self.transition.synchronize(&self.session);
        self.abandon_failed_copy();
        if self.allow_close || self.transition.intent.is_some() {
            return;
        }
        self.request_transition(TransitionCommand::Leave);
        self.pending_quit = self.pending_transition();
        self.submit_active_inputs = true;
    }

    pub(super) fn begin_new_transition(&mut self) {
        self.transition.synchronize(&self.session);
        self.abandon_failed_copy();
        if self.transition.intent.is_some() {
            return;
        }
        self.request_transition(TransitionCommand::Leave);
        self.pending_new = self.pending_transition();
        self.submit_active_inputs = true;
    }

    pub(super) fn begin_close_transition(&mut self) {
        if !self.welcome_host {
            return;
        }
        self.transition.synchronize(&self.session);
        self.abandon_failed_copy();
        if self.transition.intent.is_some() {
            return;
        }
        self.request_transition(TransitionCommand::Leave);
        self.pending_close = self.pending_transition();
        self.submit_active_inputs = true;
    }

    /// Only the shell may drop the editor after its own Close intent settles.
    pub(super) fn take_closed_project(&mut self) -> bool {
        if self.pending_close.is_none()
            || self.pending_close != self.pending_transition()
            // Save As can leave an original-file worker behind a clean binding.
            // Keep its mailbox alive before consuming readiness and dropping us.
            || self.autosave.has_in_flight_write()
            || self.take_ready_transition().is_none()
        {
            return false;
        }
        self.pending_close = None;
        true
    }

    fn abandon_failed_copy(&mut self) {
        // A completed failed copy leaves the active binding unchanged. A new
        // Open or Close may abandon that destination and settle the original.
        if self.transition.destination_failure.is_some()
            && matches!(self.transition.outcome, TransitionOutcome::Failed(_))
            && self
                .transition
                .intent
                .as_ref()
                .is_some_and(|intent| intent.command == TransitionCommand::SaveAs)
        {
            self.cancel_transition();
        }
    }

    pub(super) fn begin_open_transition(&mut self, path: PathBuf) {
        self.transition.synchronize(&self.session);
        self.abandon_failed_copy();
        // The first command owns the gate; repeated choices cannot retarget it.
        if self.transition.intent.is_some() {
            return;
        }
        self.request_transition(TransitionCommand::Leave);
        self.pending_open = self.pending_transition().map(|intent| (intent, path));
        // Open is dispatched after the toolbar, but before the active editor.
        self.submit_active_inputs = true;
    }

    pub(super) fn advance_transition(&mut self, ctx: &egui::Context) {
        self.transition.synchronize(&self.session);
        if self
            .pending_open
            .as_ref()
            .is_some_and(|(intent, _)| self.transition.intent.as_ref() != Some(intent))
        {
            self.pending_open = None;
        }
        if self.pending_new != self.pending_transition() {
            self.pending_new = None;
            self.creation.cancel();
        }
        if self.pending_close != self.pending_transition() {
            self.pending_close = None;
        }
        if self.pending_quit != self.pending_transition() {
            self.pending_quit = None;
        }
        let Some(intent) = self.transition.intent.clone() else {
            return;
        };
        if !self.resolve_transition_inputs() {
            return;
        }
        match intent.command {
            TransitionCommand::Leave => {
                if let Some(job) = self.autosave.flush(&self.session) {
                    self.start_autosave(ctx, job);
                }
                self.transition
                    .settle_leave(&self.session, self.autosave.status(&self.session));
                if self.pending_new.is_some()
                    && self.transition.outcome == TransitionOutcome::NeedsName
                    && self.save(true)
                {
                    // Name the outgoing edited document separately before New.
                    self.begin_new_transition();
                }
                if self.pending_close.is_some()
                    && self.transition.outcome == TransitionOutcome::NeedsName
                    && self.save(true)
                {
                    // Naming is part of Close; unlike failure rescue, finish leaving
                    // after publication. Cancellation leaves the untitled editor open.
                    self.begin_close_transition();
                }
                if self.pending_quit.is_some() {
                    if self.transition.outcome == TransitionOutcome::NeedsName && self.save(true) {
                        // Naming completes Quit; a failure rescue instead clears it.
                        self.begin_quit_transition();
                    }
                    if self.autosave.has_in_flight_write() {
                        if self.transition.outcome == TransitionOutcome::Ready {
                            self.transition.outcome = TransitionOutcome::Saving;
                        }
                    } else if self.pending_quit == self.pending_transition()
                        && self.take_ready_transition().is_some()
                    {
                        self.pending_quit = None;
                        self.allow_close = true;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                if self.pending_open.is_some() && self.take_ready_transition().is_some() {
                    let (_, path) = self.pending_open.take().unwrap();
                    self.perform_replace(ReplaceAction::Open(path), false);
                    ctx.request_repaint();
                }
            }
            TransitionCommand::SaveAs => {
                // Destination failures need an explicit retry, not a per-frame loop.
                if let Some(error) = self.transition.destination_failure.clone() {
                    self.transition.outcome = TransitionOutcome::Failed(error);
                } else {
                    if self.transition.destination.is_none() {
                        self.save(true);
                    } else {
                        self.publish_ready_copy();
                    }
                }
            }
        }
    }
    pub(super) fn transition_controls(&mut self, ctx: &egui::Context) {
        if self.transition.outcome == TransitionOutcome::BlockedInput {
            // Keep the Design toolbar and right-hand repair field exposed;
            // price editors use the central workspace and need the top placement.
            let (anchor, offset) = if self.destination == Destination::Design {
                (egui::Align2::LEFT_BOTTOM, [16., -16.])
            } else {
                (egui::Align2::CENTER_TOP, [0., 100.])
            };
            egui::Window::new("Resolve input before continuing")
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .default_width(390.)
                .anchor(anchor, offset)
                .show(ctx, |ui| {
                    ui.label("Correct the marked input or keep its accepted value.");
                    if self.button(ui, "transition.fix_input", "Fix it")
                        && let Some(key) = self
                            .field_errors
                            .keys()
                            .next()
                            .or_else(|| self.dirty_fields.iter().next())
                        && let Some(id) = self.field_ids.get(key)
                    {
                        ctx.memory_mut(|m| m.request_focus(*id));
                    }
                    if self.button(ui, "transition.keep_previous", "Keep previous value") {
                        self.transition.unresolved_inputs.clear();
                        self.clear_input_drafts();
                    }
                    if self.button(ui, "transition.cancel", "Cancel") {
                        self.cancel_transition();
                    }
                });
        } else if let TransitionOutcome::Failed(error) = self.transition.outcome.clone()
            && self
                .transition
                .intent
                .as_ref()
                .is_some_and(|i| i.command == TransitionCommand::SaveAs)
        {
            egui::Window::new("Couldn't save")
                .collapsible(false)
                .show(ctx, |ui| {
                    ui.colored_label(appearance::RED, error);
                    if self.button(ui, "transition.retry", "Try again") {
                        self.transition.destination_failure = None;
                        self.transition.outcome = TransitionOutcome::Idle;
                    }
                    if self.button(ui, "transition.cancel", "Cancel") {
                        self.cancel_transition();
                    }
                });
        }
    }
}
