//! Native scheduling and worker execution for the application autosave driver.
use super::*;
use crate::application::autosave::{SaveJob, SaveStatus};
use std::{path::Path, sync::Arc};

pub(super) type Writer = dyn Fn(&Project, &Path) -> Result<(), String> + Send + Sync;
pub(super) type Completion = (SaveJob, Result<(), String>);

impl DesignerApp {
    /// Replace the monotonic elapsed clock and rebase its periodic schedule.
    /// The new clock may have a different epoch; outstanding saves are retained.
    pub fn set_autosave_clock(&mut self, clock: Box<dyn Fn() -> Duration + Send + Sync>) {
        self.autosave.rebase_clock(clock());
        self.autosave_clock = clock;
    }

    /// Replace storage at the worker boundary; accepted state still uses the same driver.
    pub fn set_autosave_writer(&mut self, writer: Box<Writer>) {
        self.autosave_writer = Arc::from(writer);
    }

    pub(super) fn poll_autosave(&mut self, ctx: &egui::Context) {
        while let Ok((job, result)) = self.autosave_completed.try_recv() {
            self.autosave.complete(&mut self.session, job, result);
        }
        if let Some(job) = self.autosave.check(&self.session, (self.autosave_clock)()) {
            self.start_autosave(ctx, job);
        }
    }

    pub(super) fn start_autosave(&self, ctx: &egui::Context, job: SaveJob) {
        let writer = self.autosave_writer.clone();
        let completed = self.autosave_sender.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                job.write_with(writer.as_ref())
            }))
            .unwrap_or_else(|_| Err("The save worker stopped unexpectedly. Try again.".into()));
            let _ = completed.send((job, result));
            ctx.request_repaint();
        });
    }

    pub(super) fn autosave_status(&self, ui: &mut egui::Ui) {
        let text = if self.session.path.is_none() {
            "Not saved"
        } else {
            match self.autosave.status(&self.session) {
                SaveStatus::Pending | SaveStatus::Saving => "Saving…",
                SaveStatus::Saved => "Saved",
                SaveStatus::Failed(_) => "Couldn't save",
            }
        };
        ui.small(text);
    }

    pub(super) fn autosave_failure_actions(&mut self, ui: &mut egui::Ui) {
        if let Some(warning) = self.session.save_warning() {
            ui.colored_label(appearance::RED, format!("Recovery copy kept: {warning}"));
        }
        if let SaveStatus::Failed(error) = self.autosave.status(&self.session) {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(appearance::RED, "Couldn't save")
                    .on_hover_text(error);
                if self.button(ui, "autosave.retry", "Try again")
                    && let Some(job) = self.autosave.retry(&self.session)
                {
                    self.start_autosave(ui.ctx(), job);
                }
                if self.button(ui, "autosave.save_copy", "Save a copy…") {
                    self.save_requested = Some(true);
                }
            });
        }
    }
}
