//! Searchable supplier/product settings. Cleanup is requested only after current edits are accepted.
use super::*;
#[derive(Default)]
pub(super) struct CatalogUi {
    hardware_query: String,
    pub material_details: bool,
    pub material_colors: BTreeMap<String, (Option<PlywoodAppearance>, String)>,
    pub plywood: super::plywood_selection::DefaultsDraft,
    pub stock_material: Option<String>,
    pub family: Option<super::plywood_catalog::FamilyDraft>,
    pub hardware_products: bool,
    pub stock_offers: bool,
    pub material_selected: Option<String>,
    pub profile_selected: Option<String>,
    hardware_selected: Option<String>,
    pub stock_selected: Option<String>,
    pub stock_query: String,
    reveal: Option<String>,
    editing: Option<String>,
    pub removal: Option<Removal>,
    error: Option<(String, String)>,
    error_reveal: bool,
}
pub(super) enum Removal {
    Hardware(String),
    Stock(String),
}
fn matches(query: &str, fields: &[&str]) -> bool {
    let haystack = fields.join(" ").to_lowercase();
    query
        .split_whitespace()
        .all(|word| haystack.contains(&word.to_lowercase()))
}
impl DesignerApp {
    fn catalog_search(&mut self, ui: &mut egui::Ui, hardware: bool) {
        let (key, query) = if hardware {
            ("catalog.hardware.search", &mut self.catalog.hardware_query)
        } else {
            ("catalog.stock.search", &mut self.catalog.stock_query)
        };
        let (response, clear) = ui
            .horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let clear =
                        ui.add_enabled(!query.is_empty(), egui::Button::new("Clear search"));
                    let r = ui.add(
                        egui::TextEdit::singleline(query)
                            .hint_text(if hardware {
                                "Search name, SKU or product type"
                            } else {
                                "Search stock, material or type"
                            })
                            .desired_width((ui.available_width() - 12.).max(100.)),
                    );
                    if clear.clicked() {
                        query.clear();
                    }
                    (r, clear)
                })
                .inner
            })
            .inner;
        if response.changed() || clear.clicked() {
            self.catalog.editing = None;
        }
        self.remember(key, &response);
        self.remember(format!("{key}.clear"), &clear);
    }

    fn reveal_catalog_entry(
        &mut self,
        ui: &mut egui::Ui,
        id: &str,
        hardware: bool,
        header: &egui::Response,
    ) {
        let key = format!(
            "catalog.{}.{id}.name",
            if hardware { "hardware" } else { "stock" }
        );
        if let Some(rect) = self.widget_rects.get(&key).copied() {
            if self
                .widget_rects
                .get("setup.viewport")
                .copied()
                .unwrap_or_else(|| ui.clip_rect())
                .shrink(4.)
                .contains_rect(rect)
            {
                self.catalog.reveal = None;
            } else {
                ui.scroll_to_rect(rect, Some(egui::Align::Min));
            }
        } else {
            header.scroll_to_me(Some(egui::Align::Center));
        }
    }
    fn catalog_remove_button(&mut self, ui: &mut egui::Ui, id: &str, hardware: bool) {
        let key = format!(
            "catalog.{}.{}.remove",
            if hardware { "hardware" } else { "stock" },
            id
        );
        if self.button(
            ui,
            &key,
            if hardware {
                "Remove unused product…"
            } else {
                "Remove unused supplier offer…"
            },
        ) {
            self.catalog.error = None;
            self.catalog.error_reveal = false;
            self.catalog.removal = Some(if hardware {
                Removal::Hardware(id.into())
            } else {
                Removal::Stock(id.into())
            });
        }
        if let Some((target, message)) = &self.catalog.error
            && target == id
        {
            let r = ui.colored_label(appearance::AMBER_INK, message);
            self.remember(format!("{key}.reason"), &r);
            if self.catalog.error_reveal {
                if self
                    .widget_rects
                    .get("setup.viewport")
                    .copied()
                    .unwrap_or_else(|| ui.clip_rect())
                    .shrink(4.)
                    .contains_rect(r.rect)
                {
                    self.catalog.error_reveal = false;
                } else {
                    r.scroll_to_me(Some(egui::Align::Center));
                }
            }
        }
    }
    pub(super) fn finish_catalog_removal(&mut self, desired: Option<Project>) {
        let Some(request) = self.catalog.removal.take() else {
            return;
        };
        let id = match &request {
            Removal::Hardware(id) | Removal::Stock(id) => id.clone(),
        };
        let mut desired = desired.unwrap_or_else(|| self.session.project().clone());
        desired.revision = self.session.project().revision;
        if self.pending.is_some()
            || desired != *self.session.project()
            || !self.field_errors.is_empty()
            || !self.dirty_fields.is_empty()
        {
            self.catalog.error_reveal = true;
            self.catalog.error = Some((id, "Finish or correct the current edits/review, then request removal again. Nothing was removed.".into()));
            return;
        }
        let preview = match request {
            Removal::Hardware(id) => self.session.preview_remove_hardware(&id),
            Removal::Stock(id) => self.session.preview_remove_stock(&id),
        };
        match preview {
            Ok(preview) => {
                self.pending = Some(preview);
                self.project_setup_open = false;
                self.catalog.error = None;
            }
            Err(error) => {
                self.catalog.error_reveal = true;
                self.status = error.clone();
                self.catalog.error = Some((id, error));
            }
        }
    }
    fn catalog_entries(
        &mut self,
        ui: &mut egui::Ui,
        entries: &[(String, String)],
        selected: &mut Option<String>,
        hardware: bool,
    ) {
        egui::Frame::new()
            .fill(appearance::ROW)
            .inner_margin(10.)
            .corner_radius(6)
            .show(ui, |ui| {
                ui.set_width(210.);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.strong(if hardware {
                        "Products"
                    } else {
                        "Stock & offcuts"
                    });
                    ui.small(format!("{} entries", entries.len()));
                    egui::ScrollArea::vertical()
                        .id_salt(("catalog.list", hardware))
                        .max_height(300.)
                        .show(ui, |ui| {
                            self.widget_rects.insert(
                                if hardware {
                                    "catalog.hardware.list"
                                } else {
                                    "catalog.stock.list"
                                }
                                .into(),
                                input_fields::scroll_viewport(ui),
                            );
                            for (id, title) in entries {
                                let r = ui.add_sized(
                                    [ui.available_width(), 38.],
                                    egui::Button::selectable(selected.as_ref() == Some(id), title)
                                        .truncate(),
                                );
                                self.remember(
                                    format!(
                                        "catalog.{}.{id}.open",
                                        if hardware { "hardware" } else { "stock" }
                                    ),
                                    &r,
                                );
                                if r.clicked() {
                                    *selected = Some(id.clone());
                                    self.catalog.editing = None;
                                }
                                r.on_hover_text(title);
                            }
                            if entries.is_empty() {
                                ui.label("No matches. Clear the search or add an entry.");
                            }
                        });
                });
            });
    }
    pub(super) fn project_stock(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        self.catalog_search(ui, false);
        if let Some(material) = self
            .catalog
            .stock_material
            .as_ref()
            .and_then(|id| project.material(id))
        {
            ui.label(format!("Offers for {}", material.name));
            if self.button(ui, "stock.show_all", "Show all stock & offers") {
                self.catalog.stock_material = None;
            }
        }
        if self.button(ui, "stock.add", "+ Stock / offcut")
            && let Some(m) = self
                .catalog
                .stock_material
                .as_ref()
                .and_then(|id| project.material(id))
                .or_else(|| project.materials.first())
        {
            let id = new_id("stock");
            project.stocks.push(Stock {
                id: id.clone(),
                name: "New stock".into(),
                material_id: m.id.clone(),
                kind: StockKind::Sheet,
                width: l("48"),
                length: l("96"),
                available: None,
                price_cents: None,
                price_unit: PriceUnit::Each,
                package_quantity: 1,
                existing: false,
                supplier: String::new(),
                source: String::new(),
            });
            self.catalog.stock_query.clear();
            self.catalog.reveal = Some(id.clone());
            self.catalog.stock_selected = Some(id);
        }
        let entries: Vec<_> = project
            .stocks
            .iter()
            .filter(|s| {
                self.catalog
                    .stock_material
                    .as_ref()
                    .is_none_or(|id| &s.material_id == id)
            })
            .filter(|s| {
                self.catalog.editing.as_deref() == Some(&s.id)
                    || matches(
                        &self.catalog.stock_query,
                        &[
                            &s.name,
                            project
                                .material(&s.material_id)
                                .map_or("", |m| m.name.as_str()),
                            &format!("{:?}", s.kind),
                        ],
                    )
            })
            .map(|s| {
                (
                    s.id.clone(),
                    format!(
                        "{} · {} × {}{}",
                        s.name,
                        self.dimension(s.width),
                        self.dimension(s.length),
                        if s.existing || s.kind == StockKind::Offcut {
                            " · owned"
                        } else {
                            ""
                        }
                    ),
                )
            })
            .collect();
        let mut selected = self.catalog.stock_selected.clone();
        ui.horizontal_top(|ui| {
            self.catalog_entries(ui, &entries, &mut selected, false);
            ui.add_space(8.);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                let Some(s) = project.stocks.iter_mut().find(|s| {
                    selected.as_ref() == Some(&s.id) && entries.iter().any(|(id, _)| id == &s.id)
                }) else {
                    ui.label("Choose a stock size or offcut to edit its details.");
                    return;
                };
                let material = project
                    .materials
                    .iter()
                    .find(|m| m.id == s.material_id)
                    .map_or("", |m| m.name.as_str());
                ui.heading("Stock details");
                ui.label("Stock / offer name");
                let name = ui.text_edit_singleline(&mut s.name);
                if name.has_focus() {
                    self.catalog.editing = Some(s.id.clone());
                }
                self.remember(format!("catalog.stock.{}.name", s.id), &name);
                egui::ComboBox::from_id_salt(format!("stock.{}.material", s.id))
                    .selected_text(material)
                    .show_ui(ui, |ui| {
                        for m in &project.materials {
                            ui.selectable_value(&mut s.material_id, m.id.clone(), &m.name);
                        }
                    });
                egui::ComboBox::from_id_salt(format!("stock.{}.kind", s.id))
                    .selected_text(format!("{:?}", s.kind))
                    .show_ui(ui, |ui| {
                        for kind in [StockKind::Sheet, StockKind::Board, StockKind::Offcut] {
                            ui.selectable_value(&mut s.kind, kind, format!("{kind:?}"));
                        }
                    });
                self.length(ui, &format!("stock.{}.width", s.id), "Width", &mut s.width);
                self.length(
                    ui,
                    &format!("stock.{}.length", s.id),
                    "Length",
                    &mut s.length,
                );
                ui.checkbox(&mut s.existing, "Already owned / offcut");
                let mut limited = s.available.is_some();
                if ui.checkbox(&mut limited, "Limited quantity").changed() {
                    s.available = limited.then_some(1);
                }
                if let Some(n) = &mut s.available {
                    ui.add(egui::DragValue::new(n).range(0..=10000));
                }
                let unit = price(
                    ui,
                    &s.id,
                    &mut s.price_cents,
                    &mut s.price_unit,
                    &mut s.package_quantity,
                    &project.currency,
                    false,
                );
                self.remember(format!("price.{}.unit", s.id), &unit);
                ui.label("Supplier");
                ui.text_edit_singleline(&mut s.supplier);
                ui.label("Price source / reference");
                ui.text_edit_singleline(&mut s.source);
                self.catalog_remove_button(ui, &s.id, false);
                if self.catalog.reveal.as_deref() == Some(&s.id) {
                    self.reveal_catalog_entry(ui, &s.id, false, &name);
                }
            });
        });
        self.catalog.stock_selected = selected;
    }
    pub(super) fn project_hardware_products(&mut self, ui: &mut egui::Ui, project: &mut Project) {
        let focused = self.hardware_focus.is_some();
        if !focused {
            self.catalog_search(ui, true);
            if self.button(ui, "hardware.add_pin", "+ Shelf-support product") {
                let id = new_id("shelf-pin");
                project.hardware.push(Hardware {
                    id: id.clone(),
                    name: "New shelf support — enter product".into(),
                    sku: String::new(),
                    kind: HardwareKind::ShelfPin,
                    revision: 1,
                    source: String::new(),
                    verified: false,
                    price_cents: None,
                    price_unit: PriceUnit::Each,
                    package_quantity: 1,
                    supplier: String::new(),
                    slide: None,
                    pull: None,
                    hinge: None,
                    accessories: vec![],
                    pin: Some(PinRules {
                        diameter: Length::mm(5, 1),
                        depth: Length::mm(8, 1),
                        front_offset: l("2"),
                        rear_offset: l("2"),
                    }),
                });
                self.catalog.hardware_query.clear();
                self.catalog.reveal = Some(id.clone());
                self.catalog.hardware_selected = Some(id);
            }
        }
        let entries: Vec<_> = project
            .hardware
            .iter()
            .filter(|h| {
                if let Some(id) = &self.hardware_focus {
                    id == &h.id
                } else {
                    self.catalog.editing.as_deref() == Some(&h.id)
                        || matches(
                            &self.catalog.hardware_query,
                            &[&h.name, &h.sku, &format!("{:?}", h.kind)],
                        )
                }
            })
            .map(|h| {
                (
                    h.id.clone(),
                    if h.sku.is_empty() {
                        h.name.clone()
                    } else {
                        format!("{} · {}", h.name, h.sku)
                    },
                )
            })
            .collect();
        let mut selected = self
            .hardware_focus
            .clone()
            .or_else(|| self.catalog.hardware_selected.clone());
        ui.horizontal_top(|ui| {
            if !focused { self.catalog_entries(ui, &entries, &mut selected, true); ui.add_space(8.); }
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                let Some(h) = project.hardware.iter_mut().find(|h| selected.as_ref() == Some(&h.id) && entries.iter().any(|(id, _)| id == &h.id)) else { ui.label("Choose a product to edit its specifications and price."); return; };
                ui.heading("Product details");
                ui.push_id(&h.id, |ui| {
                        ui.label("Product name");let r=ui.text_edit_singleline(&mut h.name);if r.has_focus(){self.catalog.editing=Some(h.id.clone());}self.remember(format!("catalog.hardware.{}.name",h.id),&r);
                        ui.horizontal(|ui| {ui.label("SKU");ui.text_edit_singleline(&mut h.sku);});
                        ui.horizontal(|ui| {ui.label("Revision");ui.add(egui::DragValue::new(&mut h.revision).range(1..=10000));});
                        ui.label("Manufacturer specification / installation source");ui.text_edit_singleline(&mut h.source);
                        ui.checkbox(&mut h.verified,"Manufacturer dimensional rules checked");
                        if let Some(pull)=&mut h.pull {
                            ui.horizontal_wrapped(|ui| {ui.label("Fixings per handle");ui.add(egui::DragValue::new(&mut pull.fixing_count).range(1..=2));});
                            self.optional_length(ui,&format!("pull.{}.spacing",h.id),"Handle hole spacing",&mut pull.hole_spacing);
                            ui.small("Confirm the actual handle, bolt thread/length and prototype retention before drilling or approving attachment.");
                        }
                        if h.kind==HardwareKind::ShelfPin {
                            if h.pin.is_none() && self.button(ui,&format!("pin.{}.add_rules",h.id),"Enter support drilling rules") {h.pin=Some(PinRules{diameter:Length::mm(5,1),depth:Length::mm(8,1),front_offset:l("2"),rear_offset:l("2")});}
                            if let Some(pin)=&mut h.pin {
                                for (field,label,value) in [("diameter","Bore diameter",&mut pin.diameter),("depth","Bore depth",&mut pin.depth),("front_offset","Front-edge offset",&mut pin.front_offset),("rear_offset","Rear-edge offset",&mut pin.rear_offset)] {self.length(ui,&format!("pin.{}.{field}",h.id),label,value);}
                                ui.small("Use the selected support maker's diameter, depth and setbacks. A generic 5 mm name alone does not establish these rules.");
                            }
                        }
                        let unit=price(ui,&h.id,&mut h.price_cents,&mut h.price_unit,&mut h.package_quantity,&project.currency,true);self.remember(format!("price.{}.unit",h.id),&unit);
                        ui.label("Supplier");ui.text_edit_singleline(&mut h.supplier);
                        if matches!(h.kind,HardwareKind::Slide|HardwareKind::Hinge) {ui.small("Slide/hinge rule parameters and accessories remain available in source JSON.");}
                        self.catalog_remove_button(ui,&h.id,true);
                        if self.catalog.reveal.as_deref() == Some(&h.id) { self.reveal_catalog_entry(ui, &h.id, true, &r); }
                });
            });
        });
        self.catalog.hardware_selected = selected;
    }
}
