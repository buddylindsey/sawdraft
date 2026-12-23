//! DIY buying surface over the existing scoped reports; no independent purchasing model.
use super::appearance::{AMBER, AMBER_INK, SAGE};
use super::*;
use crate::{
    project_work::{self, ProcurementRow, ProcurementSummary},
    ui::shopping::ReportCache,
};
use std::collections::BTreeSet;

pub(super) fn money(currency: &str, cents: i64) -> String {
    crate::money::format(currency, cents)
}
pub(super) fn price_unit(unit: PriceUnit) -> &'static str {
    match unit {
        PriceUnit::Each => "each",
        PriceUnit::Pair => "pair",
        PriceUnit::Set => "set",
        PriceUnit::Package => "package",
        PriceUnit::BoardFoot => "board ft",
        PriceUnit::LinearFoot => "linear ft",
    }
}
pub(super) fn needs_price(row: &ProcurementRow) -> bool {
    row.to_order > 0.
        && if row.offers.is_empty() {
            matches!(
                row.basis,
                SupplyBasis::Hardware { .. } | SupplyBasis::BulkBoardFeet { .. }
            ) && row.unit_price_cents.is_none()
        } else {
            row.offers
                .iter()
                .any(|offer| offer.unit_price_cents.is_none())
        }
}
pub(super) fn hardware_price_unit(h: &Hardware) -> String {
    if h.package_quantity > 1 {
        format!(
            "package of {} {}",
            h.package_quantity,
            match h.price_unit {
                PriceUnit::Pair => "pairs",
                PriceUnit::Set => "sets",
                _ => "items",
            }
        )
    } else {
        price_unit(h.price_unit).into()
    }
}
pub(super) fn stock_price_unit(stock: &Stock) -> String {
    if stock.package_quantity > 1
        && !matches!(
            stock.price_unit,
            PriceUnit::BoardFoot | PriceUnit::LinearFoot
        )
    {
        format!(
            "package of {} {}",
            stock.package_quantity,
            if stock.kind == StockKind::Sheet {
                "sheets"
            } else {
                "boards"
            }
        )
    } else if stock.price_unit == PriceUnit::Each {
        if stock.kind == StockKind::Sheet {
            "sheet"
        } else {
            "board"
        }
        .into()
    } else {
        price_unit(stock.price_unit).into()
    }
}

impl DesignerApp {
    pub(super) fn simple_shopping(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        if self.advanced_shopping {
            if self.button(ui, "shopping.back", "← Your shopping list") {
                self.advanced_shopping = false;
                self.supply_records_open = false;
            }
            if self.supply_records_open {
                self.shopping_purchases(ui);
            } else {
                self.shopping_existing(ui);
            }
            return;
        }
        ui.add_space(8.);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Your shopping list").font(appearance::bold(
                    ui.ctx(),
                    if ui.available_width() < 1100. {
                        28.
                    } else {
                        34.
                    },
                )),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.button(ui, "shopping.materials", "Materials & hardware") {
                    self.project_setup_open = true;
                }
                if self.button(ui, "project.catalog", "Enter prices") {
                    self.shopping_catalog_open = true;
                }
                let r = ui.add(
                    egui::Button::new(
                        egui::RichText::new("     Export PDF & lists…")
                            .font(appearance::bold(ui.ctx(), 16.))
                            .color(Color32::WHITE),
                    )
                    .fill(appearance::GREEN)
                    .min_size(Vec2::new(260., 42.)),
                );
                super::shopping_art::printer(ui.painter(), r.rect);
                self.remember("shopping.print", &r);
                r.clone().on_hover_text(
                    "Save this scope's PDF packet and CSV lists. Open the PDF to print.",
                );
                if r.clicked() {
                    self.export();
                }
            });
        });
        // Loading contains fewer rows than a ready report. Preserve the user's
        // position across that temporary contraction, especially while editing
        // a price near the bottom of a long list. A different scope starts fresh.
        let scroll_key = ui.id().with((
            "shopping.report.scroll",
            self.session.instance_id(),
            self.scope_kind(),
            &self.output_target,
        ));
        let previous = ui
            .ctx()
            .data_mut(|data| data.get_temp::<(bool, Vec2)>(scroll_key))
            .unwrap_or_default();
        let mut scroll = egui::ScrollArea::vertical().id_salt("shopping_scroll");
        if previous.0 {
            scroll = scroll.scroll_offset(previous.1);
        }
        let response = scroll.show(ui, |ui| {
            self.widget_rects.insert("shopping.viewport".into(), input_fields::scroll_viewport(ui));
        let initial = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                self.contextual_target(ui);
                let label = match self.scope_kind() {
                    "project" => "Whole project",
                    "room" => "Room",
                    "run" => "Wall / island",
                    "cabinet" => "Cabinet",
                    _ => "Built-in",
                };
                ui.add(egui::Label::new(format!("{label} · {}", self.scope_name())).wrap());
                ui.label(e);
                return false;
            }
        };
        ui.add_space(5.);
        ui.horizontal(|ui| {
            self.shopping_thumbnail(ui, &initial);
            ui.vertical(|ui| {
                self.contextual_target(ui);
                let label = match self.scope_kind() {
                    "project" => "Whole project",
                    "room" => "Room",
                    "run" => "Wall / island",
                    "cabinet" => "Cabinet",
                    _ => "Built-in",
                };
                ui.add(egui::Label::new(format!("{label} · {}", self.scope_name())).wrap());
                let count = initial
                    .project
                    .rooms
                    .iter()
                    .flat_map(|r| &r.runs)
                    .flat_map(|r| &r.cabinets)
                    .count();
                ui.label(format!(
                    "{count} cabinet{} · includes uppers where present",
                    if count == 1 { "" } else { "s" }
                ));
                ui.small(
                    "Buying quantities for this selection. Whole sheets and packages included.",
                );
            });
        });
        // A scope selection above must update totals and rows together in the same frame.
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return false;
            }
        };
        let buying = project_work::procurement(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
            &self.output_target,
        );
        ui.add_space(8.);
        self.shopping_summary(ui, &report, &buying);
        self.shopping_before_buy(ui, &report, &buying);
        if !report.design.crowns.is_empty() {
            egui::Frame::new().fill(appearance::ROW).stroke(Stroke::new(1.,appearance::BORDER)).corner_radius(8).inner_margin(14.).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                ui.heading("Crown trim · specify before buying");
                for crown in &report.design.crowns {
                    ui.horizontal_wrapped(|ui| {ui.strong(format!("{} · {}",crown.name,crown.spec.style.label()));ui.label(format!("≈ {:.2} linear ft",crown.coverage.inches()/12.));});
                    ui.small(format!("{} high · {} projection · front and exposed returns",self.dimension(crown.spec.height),self.dimension(crown.spec.projection)));
                }
                ui.colored_label(appearance::AMBER_INK,"Select matching profile/species and allow for miters, stock lengths and waste. Crown cost and cut parts are not included in totals.");
            });
        }
        let fasteners = crate::construction::pending_fasteners(&report.project, &report.design);
        if !fasteners.is_empty() {
            egui::Frame::new().fill(appearance::ROW).stroke(Stroke::new(1.,appearance::BORDER)).corner_radius(8).inner_margin(14.).show(ui,|ui|{
                ui.heading("Drawer pull bolts · specify before buying");
                for (name,count) in &fasteners { ui.label(format!("{count} required · {name}")); }
                ui.colored_label(appearance::AMBER_INK,"Planning allowance from selected pull/knob fixings. Confirm thread, length and hole spacing; prototype attachment needs a physical test. These unresolved bolts are excluded from purchase-ready totals and cost.");
            });
        }
        ui.add_space(4.);
        self.shopping_bom(ui, &report, &buying, project);
        self.shopping_price_dialog(ui.ctx(), &buying, project);
        true
        });
        let saved = if response.inner {
            (false, response.state.offset)
        } else {
            (true, previous.1)
        };
        ui.ctx()
            .data_mut(|data| data.insert_temp(scroll_key, saved));
    }

    fn shopping_summary(
        &mut self,
        ui: &mut egui::Ui,
        report: &ReportCache,
        buying: &ProcurementSummary,
    ) {
        let sheets = buying
            .rows
            .iter()
            .filter(|r| matches!(r.basis, SupplyBasis::Sheet { .. }))
            .map(|r| r.purchase_coverage)
            .sum::<f64>();
        let bf = buying
            .rows
            .iter()
            .map(|r| r.purchase_board_feet)
            .sum::<f64>();
        let sheets = if sheets == 0. { 0.0 } else { sheets };
        let bf = if bf == 0. { 0.0 } else { bf };
        let empty = report
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .all(|r| r.cabinets.is_empty());
        let missing = buying.rows.iter().filter(|r| needs_price(r)).count();
        let amount = if empty {
            "—".into()
        } else {
            match buying.total_cost_cents {
                Some(c) => money(&report.project.currency, c),
                None if buying.known_cost_cents > 0 => {
                    money(&report.project.currency, buying.known_cost_cents)
                }
                _ => "Cost unknown".into(),
            }
        };
        let complete = buying.total_cost_cents.is_some();
        let frame = egui::Frame::new()
            .fill(SAGE)
            .stroke(Stroke::new(1., appearance::BORDER))
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(20, 12))
            .show(ui, |ui| {
                let size = if ui.available_width() < 1100. {
                    25.
                } else {
                    31.
                };
                ui.columns(3, |cols| {
                    for (i, (value, caption, key)) in [
                        (
                            format!("{sheets:.0} sheets"),
                            "Plywood & sheet goods".to_string(),
                            "shopping.total.sheets",
                        ),
                        (
                            format!("{bf:.2} board ft"),
                            "Hardwood to buy · allowance included".to_string(),
                            "shopping.total.hardwood",
                        ),
                        (
                            amount,
                            if empty {
                                "Add cabinets to calculate".into()
                            } else if complete {
                                "Estimated remaining cost".into()
                            } else {
                                if buying.known_cost_cents > 0 {
                                    "Known subtotal · estimate incomplete".into()
                                } else {
                                    "Enter prices to estimate cost".into()
                                }
                            },
                            "shopping.total.cost",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let r = cols[i].label(
                            egui::RichText::new(value).font(appearance::bold(cols[i].ctx(), size)),
                        );
                        self.remember(key, &r);
                        let caption = cols[i].small(caption);
                        self.remember(format!("{key}.caption"), &caption);
                        if i == 2 && missing > 0 {
                            cols[i].small(format!(
                                "{missing} price{} needed",
                                if missing == 1 { "" } else { "s" }
                            ));
                        }
                    }
                });
            });
        self.remember("shopping.summary", &frame.response);
    }

    fn shopping_before_buy(
        &mut self,
        ui: &mut egui::Ui,
        report: &ReportCache,
        buying: &ProcurementSummary,
    ) {
        let unresolved = report
            .design
            .parts
            .iter()
            .filter(|p| !p.ready)
            .map(|p| p.cabinet_id.as_str())
            .chain(
                report
                    .design
                    .hardware
                    .iter()
                    .filter(|h| !h.ready)
                    .map(|h| h.cabinet_id.as_str()),
            )
            .collect::<BTreeSet<_>>()
            .len();
        let has_checks = unresolved > 0
            || !report.cuts.exclusions.is_empty()
            || !buying.issues.is_empty()
            || report
                .design
                .issues
                .iter()
                .any(|i| i.severity == Severity::Error);
        if !has_checks {
            return;
        }
        ui.add_space(8.);
        let mut reasons = Vec::new();
        if unresolved > 0 {
            reasons.push(format!("{unresolved} cabinets need build details"));
        } else if !report.cuts.exclusions.is_empty() {
            reasons.push(format!(
                "{} parts need suitable stock",
                report.cuts.exclusions.len()
            ));
        }
        if !buying.issues.is_empty() {
            reasons.push(format!(
                "{} supply {}",
                buying.issues.len(),
                if buying.issues.len() == 1 {
                    "check"
                } else {
                    "checks"
                }
            ));
        }
        if reasons.is_empty() {
            reasons.push("review design requirements".into());
        }
        let frame=egui::Frame::new().fill(AMBER).stroke(Stroke::new(1.,Color32::from_rgb(200,153,75))).corner_radius(7).inner_margin(12.).show(ui,|ui|{
            ui.set_min_width(ui.available_width());
            ui.horizontal_top(|ui|{
                ui.label(egui::RichText::new("!").font(appearance::bold(ui.ctx(),25.)).color(AMBER_INK));
                let width=(ui.available_width()-150.).max(200.);
                ui.allocate_ui_with_layout(Vec2::new(width,0.),egui::Layout::top_down(egui::Align::Min),|ui|{
                    ui.set_max_width(width);
                    ui.set_min_width(width);
                    ui.label(egui::RichText::new(format!("Before you buy: {}",reasons.join(" · "))).font(appearance::bold(ui.ctx(),15.)).color(AMBER_INK));
                    ui.small(if unresolved>0||!report.cuts.exclusions.is_empty(){"Some parts are missing from these totals. Review the build details before buying."}else{"Review the remaining purchasing checks. Prices are optional for estimating cost."});
                });
                if self.button(ui,"shopping.review",if self.shopping_review_open{"Hide review"}else{"Review items →"}){self.shopping_review_open = !self.shopping_review_open;}
            });
        });
        self.remember("shopping.before_buy", &frame.response);
        if self.shopping_review_open {
            ui.vertical(|ui| {
                ui.strong("Required before building / buying");
                let mut groups: BTreeMap<String, Vec<&Issue>> = BTreeMap::new();
                for issue in &report.design.issues {
                    groups
                        .entry(navigation::issue_owner_for(
                            &report.project,
                            &issue.entity_id,
                        ))
                        .or_default()
                        .push(issue);
                }
                for (owner, issues) in groups {
                    let cabinet = report.project.cabinet(&owner).map(|(_, _, c)| c);
                    let name = cabinet
                        .map(|c| c.name.clone())
                        .or_else(|| {
                            report
                                .project
                                .rooms
                                .iter()
                                .flat_map(|r| &r.runs)
                                .flat_map(|r| &r.appliance_openings)
                                .find(|o| o.id == owner)
                                .map(|o| o.name.clone())
                        })
                        .unwrap_or_else(|| "Project / installation".into());
                    ui.horizontal_wrapped(|ui| {
                        egui::CollapsingHeader::new(format!("{name} · {} checks", issues.len()))
                            .id_salt(("shopping.checks", &owner))
                            .default_open(issues.iter().any(|i| i.severity == Severity::Error))
                            .show(ui, |ui| {
                                for issue in &issues {
                                    ui.strong(navigation::issue_action(issue));
                                    ui.label(&issue.message);
                                }
                            });
                        if self.button(
                            ui,
                            &format!("shopping.review.cabinet.{owner}"),
                            "Open in Design",
                        ) {
                            self.select(owner.clone());
                            self.destination = Destination::Design;
                            self.workspace = Workspace::Elevation;
                            self.show_details = Some(true);
                        }
                    });
                }
                if !buying.issues.is_empty() {
                    ui.collapsing(
                        format!("Purchasing notes · {}", buying.issues.len()),
                        |ui| {
                            for issue in &buying.issues {
                                ui.label(issue);
                            }
                        },
                    );
                }
                ui.separator();
                ui.strong("Optional · complete the cost estimate");
                for row in buying.rows.iter().filter(|r| needs_price(r)) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("Price needed · {}", row.name));
                        if self.button(
                            ui,
                            &format!("shopping.review.price.{}", row.id),
                            "Add price",
                        ) {
                            self.shopping_bom_detail = Some(row.id.clone());
                            self.shopping_focus_row = Some(row.id.clone());
                        }
                    });
                }
            });
        }
    }

    fn shopping_thumbnail(&mut self, ui: &mut egui::Ui, report: &ReportCache) {
        let (area, response) = ui.allocate_exact_size(Vec2::new(190., 84.), Sense::hover());
        self.remember("shopping.elevation", &response);
        let Some((room, run)) = report
            .project
            .rooms
            .iter()
            .find_map(|room| room.runs.first().map(|r| (room, r)))
        else {
            return;
        };
        let scale = ((area.width() - 6.) / run.length.inches().max(1.) as f32).min(
            (area.height() - 5.) / run.effective_ceiling(room.ceiling).inches().max(1.) as f32,
        );
        let left = area.center().x - run.length.inches() as f32 * scale / 2.;
        let floor = area.bottom() - 2.;
        let rect = |x: Length, z: Length, w: Length, h: Length| {
            Rect::from_min_size(
                Pos2::new(
                    left + x.inches() as f32 * scale,
                    floor - (z + h).inches() as f32 * scale,
                ),
                Vec2::new(w.inches() as f32 * scale, h.inches() as f32 * scale),
            )
        };
        let painter = ui.painter_at(area);
        for cab in run.cabinets.iter().filter(|c| c.row == 0) {
            super::elevation_view::paint_cabinet_face(
                &painter,
                rect(
                    cab.offset,
                    if cab.kind == CabinetKind::Upper {
                        cab.mount_height
                    } else {
                        Length::ZERO
                    },
                    cab.width,
                    cab.height,
                ),
                cab,
                &report.project,
                &report.design,
                false,
                self.walnut_texture.as_ref(),
            );
        }
        for o in run
            .appliance_openings
            .iter()
            .filter(|o| o.row == 0 && !o.reserved_space)
        {
            super::appliance_face::paint(
                &painter,
                rect(o.offset, o.mount_height, o.width, o.height),
                o,
                false,
            );
        }
        response.on_hover_text(format!(
            "Representative elevation · {} / {}",
            room.name, run.name
        ));
    }

    pub(super) fn shopping_price_fields(
        &mut self,
        ui: &mut egui::Ui,
        project: &mut Project,
        row: &ProcurementRow,
    ) {
        let currency = crate::money::symbol(&project.currency).to_owned();
        match &row.basis {
            SupplyBasis::Hardware { hardware_id, .. } => {
                if let Some(h) = project.hardware.iter_mut().find(|h| h.id == *hardware_id) {
                    self.shopping_price_input(
                        ui,
                        &format!("hardware.{}", h.id),
                        &format!("{currency} / {}", hardware_price_unit(h)),
                        &mut h.price_cents,
                    );
                    if h.price_unit == PriceUnit::Package {
                        ui.small(format!("{} items per priced package", h.package_quantity));
                    }
                }
            }
            SupplyBasis::BulkBoardFeet { material_id, .. } => {
                let offer = project
                    .hardwood_purchasing
                    .entry(material_id.clone())
                    .or_default();
                self.shopping_price_input(
                    ui,
                    &format!("hardwood.{material_id}"),
                    &format!("{currency} / board ft"),
                    &mut offer.price_per_board_foot_cents,
                );
            }
            _ => {
                let mut found = false;
                for stock in project
                    .stocks
                    .iter_mut()
                    .filter(|s| row.offers.iter().any(|o| o.stock_id == s.id))
                {
                    found = true;
                    ui.small(&stock.name);
                    self.shopping_price_input(
                        ui,
                        &format!("stock.{}", stock.id),
                        &format!("{currency} / {}", stock_price_unit(stock)),
                        &mut stock.price_cents,
                    );
                }
                if !found {
                    ui.small("No priced supplier offer is available. Add compatible stock in Project settings → Saw & stock.");
                }
            }
        }
    }
    fn shopping_price_input(
        &mut self,
        ui: &mut egui::Ui,
        key: &str,
        label: &str,
        value: &mut Option<i64>,
    ) {
        let key = format!("shopping.price.{key}");
        let mut text = self.buffers.get(&key).cloned().unwrap_or_else(|| {
            value
                .map(|c| format!("{:.2}", c as f64 / 100.))
                .unwrap_or_default()
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(label);
            let r = ui.add(
                egui::TextEdit::singleline(&mut text)
                    .desired_width(115.)
                    .hint_text("Enter price"),
            );
            self.remember(&key, &r);
            if r.changed() {
                self.buffers.insert(key.clone(), text.clone());
                self.dirty_fields.insert(key.clone());
            }
            if (self.submit_active_inputs
                || r.lost_focus()
                || r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                && self.buffers.contains_key(&key)
            {
                let parsed = if text.trim().is_empty() {
                    Some(None)
                } else {
                    text.trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|x| x.is_finite() && *x >= 0. && *x <= 1_000_000.)
                        .map(|x| Some((x * 100.).round() as i64))
                };
                if let Some(price) = parsed {
                    *value = price;
                    self.resolve_input_error(&key);
                    self.dirty_fields.remove(&key);
                } else {
                    self.field_errors.insert(
                        key.clone(),
                        "Enter a nonnegative price, or leave blank for unknown.".into(),
                    );
                }
            }
        });
        if let Some(error) = self.field_errors.get(&key) {
            ui.colored_label(appearance::RED, error);
        }
    }
    fn shopping_price_dialog(
        &mut self,
        ctx: &egui::Context,
        buying: &ProcurementSummary,
        project: &mut Project,
    ) {
        let input_pending = self.transition_input_pending();
        // Supplier price drafts survive closing this window. Restore their
        // owning editor before freezing its close/collapse controls so Fix it
        // can target a rendered field even when it was hidden before Save As.
        if input_pending
            && self
                .transition
                .unresolved_inputs
                .iter()
                .any(|(entity, key)| {
                    entity == &self.input_entity && key.starts_with("shopping.price.")
                })
        {
            self.shopping_catalog_open = true;
        }
        if !self.shopping_catalog_open {
            return;
        }
        let mut open = true;
        let mut window = egui::Window::new("Enter prices").collapsible(!input_pending);
        if !input_pending {
            window = window.open(&mut open);
        }
        window.default_width(680.).show(ctx,|ui|{
            ui.label("Enter supplier prices for this shopping list. Blank means unknown; zero is a free item.");
            egui::ScrollArea::vertical().id_salt("shopping_prices").max_height(430.).show(ui,|ui|{self.widget_rects.insert("shopping.prices.viewport".into(),ui.clip_rect());for row in &buying.rows{ui.push_id(&row.id,|ui|{ui.strong(&row.name);self.shopping_price_fields(ui,project,row);ui.separator();});}});
            if self.button(ui,"shopping.prices.close","Done"){self.shopping_catalog_open=false;}
        });
        if !open {
            self.shopping_catalog_open = false;
        }
    }
}

impl DesignerApp {
    fn shopping_existing(&mut self, ui: &mut egui::Ui) {
        ui.heading("Supplies I already have");
        ui.label("Enter usable supplies you checked for this project. These quantities reduce what you need to buy.");
        ui.small("To arrange cuts on a particular offcut, add its dimensions in Project settings → Saw & stock.");
        let report = match self.cached_reports(false) {
            Ok(r) => r,
            Err(e) => {
                ui.label(e);
                return;
            }
        };
        let scope = self.output_target.clone();
        let buying = project_work::procurement(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
            &scope,
        );
        egui::ScrollArea::vertical().id_salt("shopping.existing").show(ui,|ui|{
            for row in &buying.rows {
                let old=self.session.project().material_records.iter().find(|r|r.scope_id==scope&&r.basis==row.basis).cloned();
                egui::Frame::new().fill(appearance::ROW).inner_margin(12.).show(ui,|ui|{
                    ui.strong(&row.name);
                    let key=format!("existing.{}.{}",scope,row.id);
                    let value=self.buffers.entry(key).or_insert_with(||old.as_ref().map_or(0.,|r|r.available_quantity).to_string());
                    let mut edited=None;
                    ui.horizontal(|ui|{
                        ui.label("Already have");
                        let input=ui.add(egui::TextEdit::singleline(value).desired_width(90.));
                        edited=Some(input);ui.label(project_work::supply_unit(&row.basis));
                    });
                    let value=value.parse::<f64>().unwrap_or(f64::NAN);
                    self.remember(format!("supply.existing.{}",row.id),&edited.unwrap());
                    if let Some(record)=&old && (record.ordered_quantity>0. || record.received_quantity>0.) {ui.small(format!("Recorded orders: {} · received: {}. These records are retained separately.",record.ordered_quantity,record.received_quantity));}
                    if self.button(ui,&format!("supply.record.{}",row.id),"Update shopping list") {
                        let record=MaterialRecord {id:old.as_ref().map(|r|r.id.clone()).unwrap_or_else(||new_id("supply")),scope_id:scope.clone(),basis:row.basis.clone(),available_quantity:value,ordered_quantity:old.as_ref().map_or(0.,|r|r.ordered_quantity),received_quantity:old.as_ref().map_or(0.,|r|r.received_quantity),source:old.as_ref().map(|r|r.source.clone()).filter(|s|!s.is_empty()).unwrap_or_else(||"Usable supplies checked for this project".into()),recorded_revision:self.session.project().revision};
                        self.status=match self.session.record_material(record){Ok(())=>"Shopping quantities updated.".into(),Err(e)=>e};
                    }
                });ui.add_space(8.);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_supply_updates_preserve_orders_receipts_and_can_be_corrected() {
        let p = crate::persistence::parse_project(include_str!(
            "../../examples/planning-additions.cabinet.json"
        ))
        .unwrap();
        let mut app = DesignerApp::new(
            p,
            Some(std::env::temp_dir().join(format!("supply-{}.json", uuid::Uuid::new_v4()))),
        );
        let _ = app.cached_reports(false);
        app.report_jobs.wait_until_idle();
        app.poll_report_jobs();
        let report = app.cached_reports(false).unwrap();
        let buying = project_work::procurement(
            &report.project,
            &report.design,
            &report.cuts,
            &report.estimate,
            &app.output_target,
        );
        let row = &buying.rows[0];
        let old = MaterialRecord {
            id: "checked".into(),
            scope_id: app.output_target.clone(),
            basis: row.basis.clone(),
            available_quantity: 0.,
            ordered_quantity: 2.,
            received_quantity: 1.,
            source: "Previous receipt".into(),
            recorded_revision: app.session.project().revision,
        };
        app.session.record_material(old.clone()).unwrap();
        let _ = app.cached_reports(false);
        app.report_jobs.wait_until_idle();
        app.poll_report_jobs();
        let before = app.session.project().clone();
        app.destination = Destination::Shopping;
        app.advanced_shopping = true;
        app.show_details = Some(false);
        let ctx = egui::Context::default();
        let render = |app: &mut DesignerApp, events| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600., 1000.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            );
        };
        for _ in 0..4 {
            render(&mut app, vec![]);
        }
        app.buffers.insert(
            format!("existing.{}.{}", app.output_target, row.id),
            "3".into(),
        );
        let pos = app.widget_rects[&format!("supply.record.{}", row.id)].center();
        for pressed in [true, false] {
            render(
                &mut app,
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        let record = &app.session.project().material_records[0];
        assert_eq!(record.available_quantity, 3.);
        assert_eq!(
            (record.ordered_quantity, record.received_quantity),
            (2., 1.)
        );
        assert_eq!(record.source, old.source);
        assert_eq!(record.basis, old.basis);
        assert_eq!(record.id, old.id);
        let reopened = crate::persistence::parse_project(
            &serde_json::to_string(app.session.project()).unwrap(),
        )
        .unwrap();
        assert_eq!(
            reopened.material_records,
            app.session.project().material_records
        );
        app.session
            .record_material(before.material_records[0].clone())
            .unwrap();
        assert_eq!(
            app.session.project().material_records[0].available_quantity,
            0.
        );
        assert_eq!(
            app.session.project().material_records[0].received_quantity,
            1.
        );
    }
}
