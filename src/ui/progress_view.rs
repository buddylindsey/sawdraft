use super::*;

impl DesignerApp {
    pub(super) fn progress(&mut self, ui: &mut egui::Ui) {
        ui.heading("Progress");
        let report = match self.cached_reports(false) {
            Ok(report) => report,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        ui.small(format!(
            "{} · revision {} · scope {}",
            self.session.project.name,
            self.session.project.revision,
            self.scope_name()
        ));
        let errors = report
            .design
            .issues
            .iter()
            .filter(|issue| issue.severity == Severity::Error)
            .count();
        let provisional = report
            .design
            .issues
            .iter()
            .filter(|issue| issue.severity == Severity::Provisional)
            .count();
        let warnings = report
            .design
            .issues
            .iter()
            .filter(|issue| issue.severity == Severity::Warning)
            .count();
        egui::ScrollArea::vertical().id_salt("progress_contents").show(ui,|ui| {
        ui.group(|ui| {
            ui.heading("Design readiness");
            ui.label(format!(
                "{} blocking issue(s) · {} provisional check(s) · {} note(s)",
                errors, provisional, warnings
            ));
            if report.design.issues.is_empty() {
                ui.label("No current design issues in this scope.");
            } else {
                for (index, issue) in report.design.issues.iter().enumerate() {
                    let kind = match issue.severity {
                        Severity::Error => "Fix",
                        Severity::Provisional => "Verify",
                        Severity::Warning => "Note",
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{kind} · {}", issue.message));
                        if self.button(ui, &format!("progress.issue.{index}"), "Open item") {
                            if report.project.cabinet(&issue.entity_id).is_some()
                                || report
                                    .design
                                    .parts
                                    .iter()
                                    .any(|part| part.id == issue.entity_id)
                            {
                                self.open_detail(issue.entity_id.clone());
                            } else {
                                self.destination=Destination::Design;
                                self.workspace = Workspace::Elevation;
                                self.select(issue.entity_id.clone());
                                self.show_details = Some(true);
                            }
                        }
                    });
                }
            }
        });
        ui.group(|ui| {
            ui.heading("Materials");
            ui.label(format!(
                "{} estimate line(s) · {} cut plan issue(s)",
                report.estimate.lines.len(),
                report.cuts.issues.len()
            ));
            ui.label(match report.estimate.purchase_total_cents {
                Some(cents) => format!(
                    "Estimated purchases: {} {:.2}",
                    report.estimate.currency,
                    cents as f64 / 100.
                ),
                None => format!(
                    "Known purchases: {} {:.2} · estimate incomplete",
                    report.estimate.currency,
                    report.estimate.known_purchase_cents as f64 / 100.
                ),
            });
            ui.label("Availability and orders are not recorded.");
        });
        let mut planned = 0usize;
        let mut cut = 0usize;
        let mut assembled = 0usize;
        for part in &report.design.parts {
            match report
                .project
                .progress
                .get(&part.id)
                .map(|record| record.state)
            {
                Some(BuildState::Cut) => cut += 1,
                Some(BuildState::Assembled) => assembled += 1,
                _ => planned += 1,
            }
        }
        ui.group(|ui|{
            ui.heading("Production");
            ui.label(format!("Part groups · Planned {planned} · Cut {cut} · Assembled {assembled}"));
            ui.small("Groups reflect recorded part progress. Design intent does not count as physical work.");
        });
        });
    }
}
