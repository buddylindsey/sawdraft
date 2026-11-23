use super::*;

impl DesignerApp {
    /// Show and edit the selected cabinet's independent kick plate in Details.
    pub(super) fn base_properties(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
        cabinet_id: &str,
    ) -> bool {
        let Some((_, run, cabinet)) = project.cabinet(cabinet_id) else {
            return false;
        };
        if cabinet.kind == CabinetKind::Upper {
            return false;
        }
        let run_id = run.id.clone();
        let run_name = run.name.clone();
        let run_defaults = run.platform.clone();
        let cabinet_name = cabinet.name.clone();
        let cabinet_id = cabinet.id.clone();
        if let Some((group_id, group_name)) = run
            .built_ins
            .iter()
            .find(|group| {
                group
                    .columns
                    .iter()
                    .any(|column| column.modules.iter().any(|module| module == &cabinet_id))
            })
            .map(|group| (group.id.clone(), group.name.clone()))
        {
            let panel = egui::CollapsingHeader::new(
                format!("Built-in kick plate · {group_name}"))
                .id_salt(("base_panel",&cabinet_id)).show(ui, |ui| {
                    ui.label(format!("{cabinet_name} retains an independent kick plate within this built-in group."));
                    ui.small("The group's base height and installation allowance govern this module; its kick plate remains independent.");
                    if self.button(ui, "base.open_builtin", "Open built-in group") {
                        self.select(group_id.clone());
                    }
                });
            if panel.header_response.clicked() {
                panel.header_response.scroll_to_me(Some(egui::Align::TOP));
            }
            self.remember("base.panel", &panel.header_response);
            return true;
        }
        let span = run
            .platform_spans
            .as_ref()
            .and_then(|spans| spans.iter().find(|span| span.members.contains(&cabinet_id)))
            .cloned();

        if let Some(span) = span {
            let matches_defaults = span.platform == run_defaults;
            let state = if !span.platform.enabled {
                "disabled"
            } else if matches_defaults {
                "existing · run-default snapshot"
            } else {
                "existing · custom"
            };
            let panel = egui::CollapsingHeader::new(
                format!("Kick plate · {} high · {state}", self.dimension(span.platform.height)),
            ).id_salt(("base_panel",&cabinet_id)).show(ui, |ui| {
                    ui.heading(format!("{cabinet_name} kick plate"));
                    if matches_defaults {
                        ui.label("Matches current run defaults (saved snapshot)");
                    } else {
                        ui.label("Saved custom settings · later run-default changes do not alter this kick plate");
                    }
                    ui.label(if span.platform.enabled {
                        "Existing kick plate · included with this cabinet"
                    } else {
                        "Kick plate disabled for this cabinet"
                    });
                    ui.label(format!(
                        "Dimensions: {} wide × {} deep at offset {}",
                        self.dimension(span.width), self.dimension(span.depth), self.dimension(span.offset)
                    ));
                    if self.button(ui, "base.reset", "Reset to current run defaults") {
                        if let Some(item) = project
                            .rooms
                            .iter_mut()
                            .flat_map(|room| &mut room.runs)
                            .find(|run| run.id == run_id)
                            .and_then(|run| run.platform_spans.as_mut())
                            .and_then(|spans| spans.iter_mut().find(|item| item.id == span.id))
                        {
                            item.platform = run_defaults.clone();
                        }
                        self.clear_base_buffers();
                    }
                    if let Some(item) = project
                        .rooms
                        .iter_mut()
                        .flat_map(|room| &mut room.runs)
                        .find(|run| run.id == run_id)
                        .and_then(|run| run.platform_spans.as_mut())
                        .and_then(|spans| spans.iter_mut().find(|item| item.id == span.id))
                    {
                        let enabled = ui.checkbox(&mut item.platform.enabled, "Kick plate enabled");
                        self.remember("base.enabled", &enabled);
                        self.length(ui, &format!("layout.platform.{}.height", span.id), "Kick-plate height", &mut item.platform.height);
                        self.length(ui, &format!("layout.platform.{}.setback", span.id), "Toe setback", &mut item.platform.setback);
                        self.length(ui, &format!("layout.platform.{}.width", span.id), "Width", &mut item.width);
                        self.length(ui, &format!("layout.platform.{}.depth", span.id), "Depth", &mut item.depth);
                        self.length(ui, &format!("layout.platform.{}.offset", span.id), "Position along run", &mut item.offset);
                    }
                    ui.small("These dimensions belong to this cabinet only. Other saved bases keep their own settings.");
                },
            );
            if panel.header_response.clicked() {
                panel.header_response.scroll_to_me(Some(egui::Align::TOP));
            }
            self.remember("base.panel", &panel.header_response);
            return true;
        }

        let inherited = run.platform_spans.is_none();
        let (summary, status, detail) = if inherited && run_defaults.enabled {
            (
                format!(
                    "Kick plate · {} high · existing · inherited",
                    self.dimension(run_defaults.height)
                ),
                "Existing kick plate · inherited from run defaults",
                format!(
                    "Effective dimensions: {} high · {} setback · {} wide × {} deep at offset {}",
                    self.dimension(run_defaults.height),
                    self.dimension(run_defaults.setback),
                    self.dimension(cabinet.width),
                    self.dimension(cabinet.depth),
                    self.dimension(cabinet.offset)
                ),
            )
        } else if inherited {
            (
                "Kick plate · disabled by run defaults".into(),
                "No kick plate is generated because the run default is disabled.",
                String::new(),
            )
        } else {
            (
                "Kick plate · none for this cabinet".into(),
                "No kick plate is currently generated for this cabinet.",
                "This explicit layout is separate from the run defaults.".into(),
            )
        };
        let action = if inherited && run_defaults.enabled {
            "Customize this kick plate"
        } else {
            "Add independent kick plate"
        };
        let panel = egui::CollapsingHeader::new(summary).id_salt(("base_panel",&cabinet_id)).show(ui, |ui| {
            ui.heading(format!("{cabinet_name} kick plate · {run_name}"));
            ui.label(status);
            if !detail.is_empty() {
                ui.label(detail);
            }
            if inherited && run_defaults.enabled {
                ui.small("Customizing saves this base separately. Other cabinets keep their current settings.");
            }
            if self.button(ui, "base.customize", action) {
                self.customize_base(project, &cabinet_id, &run_id);
            }
        });
        if panel.header_response.clicked() {
            panel.header_response.scroll_to_me(Some(egui::Align::TOP));
        }
        self.remember("base.panel", &panel.header_response);
        true
    }

    fn customize_base(&mut self, project: &mut Project, cabinet_id: &str, run_id: &str) {
        let mut next = project.clone();
        crate::layout::materialize_platforms(&mut next);
        let already_present = next.cabinet(cabinet_id).is_some_and(|(_, run, _)| {
            run.platform_spans.as_ref().is_some_and(|spans| {
                spans
                    .iter()
                    .any(|span| span.members.iter().any(|member| member == cabinet_id))
            })
        });
        if !already_present {
            let Some((_, run, cabinet)) = next.cabinet(cabinet_id) else {
                self.status = "Selected cabinet no longer exists.".into();
                return;
            };
            let span = PlatformSpan {
                id: format!("platform-{}", cabinet.id),
                part_prefix: cabinet.id.clone(),
                platform: Platform {
                    enabled: true,
                    ..run.platform.clone()
                },
                row: cabinet.row,
                offset: cabinet.offset,
                width: cabinet.width,
                depth: cabinet.depth,
                profile_id: cabinet.profile_id.clone(),
                profile_override: cabinet.profile_override.clone(),
                members: vec![cabinet.id.clone()],
            };
            if let Some(run) = next
                .rooms
                .iter_mut()
                .flat_map(|room| &mut room.runs)
                .find(|run| run.id == run_id)
            {
                run.platform_spans.get_or_insert_with(Vec::new).push(span);
            }
        }
        *project = next;
        self.clear_base_buffers();
    }

    fn clear_base_buffers(&mut self) {
        self.field_errors
            .retain(|key, _| !key.starts_with("layout.platform."));
        self.dirty_fields
            .retain(|key| !key.starts_with("layout.platform."));
        self.field_attempts
            .retain(|key, _| !key.starts_with("layout.platform."));
        self.buffers
            .retain(|key, _| !key.starts_with("layout.platform."));
    }
}
