//! Bench-readable pages and grouped, exact-value schedules.
use super::*;
use crate::workshop::{self, WorkshopSummary};

fn money(p: &Project, value: Option<i64>) -> String {
    value
        .map(|v| format!("{} {:.2}", p.currency, v as f64 / 100.))
        .unwrap_or_else(|| "Price missing".into())
}
fn bold_at(c: &mut String, x: f64, y: f64, size: f64, text: &str) {
    c.push_str(&format!(
        "0.12 0.18 0.20 rg BT /F2 {size:.2} Tf {x:.2} {y:.2} Td ({}) Tj ET\n",
        pdf_escape(text)
    ));
}
struct Writer<'a> {
    p: &'a Project,
    pages: &'a mut Vec<String>,
    title: String,
    content: String,
    y: f64,
    continuation: usize,
    context: String,
}
impl<'a> Writer<'a> {
    fn new(p: &'a Project, title: &str, pages: &'a mut Vec<String>) -> Self {
        Self {
            p,
            pages,
            title: title.into(),
            content: page(p, title),
            y: 522.,
            continuation: 0,
            context: String::new(),
        }
    }
    fn next(&mut self) {
        self.pages.push(std::mem::take(&mut self.content));
        self.continuation += 1;
        self.content = page(
            self.p,
            &format!("{} - continued {}", self.title, self.continuation),
        );
        self.y = 522.;
        if !self.context.is_empty() {
            let lines = wrap(&plain(&self.context), 112);
            for (index, line) in lines.iter().take(2).enumerate() {
                let text = if index == 1 && lines.len() > 2 {
                    format!("{}... (full name in CSV)", &line[..line.len().min(83)])
                } else {
                    line.clone()
                };
                bold_at(&mut self.content, 36., self.y, 10., &text);
                self.y -= 14.;
            }
            self.y -= 7.;
        }
    }
    fn ensure(&mut self, height: f64) -> bool {
        if self.y - height < 42. {
            self.next();
            true
        } else {
            false
        }
    }
    fn paragraph(&mut self, text: &str) {
        for line in wrap(&plain(text), 116) {
            self.ensure(15.);
            text_at(&mut self.content, 36., self.y, 10., &line);
            self.y -= 14.;
        }
        self.y -= 7.;
    }
    fn section(&mut self, title: &str) {
        let lines = wrap(&plain(title), 88);
        self.ensure(65.);
        self.y -= 5.;
        for line in lines {
            self.ensure(20.);
            bold_at(&mut self.content, 36., self.y, 13., &line);
            self.y -= 16.;
        }
        self.y -= 6.;
    }
    fn table_header(&mut self, headers: &[&str], widths: &[f64]) {
        self.content.push_str(&format!(
            "0.91 0.94 0.93 rg 36 {:.2} 720 23 re f\n",
            self.y - 17.
        ));
        let mut x = 36.;
        for (header, width) in headers.iter().zip(widths) {
            bold_at(&mut self.content, x + 5., self.y - 9., 9., header);
            x += width;
        }
        self.y -= 29.;
    }
    fn table(&mut self, headers: &[&str], widths: &[f64], rows: Vec<Vec<String>>) {
        self.ensure(65.);
        self.table_header(headers, widths);
        for row in rows {
            let cells: Vec<_> = row
                .iter()
                .zip(widths)
                .map(|(text, width)| wrap(&plain(text), ((width - 12.) / 5.6) as usize))
                .collect();
            let height = cells.iter().map(Vec::len).max().unwrap_or(1);
            let mut offset = 0;
            while offset < height {
                if self.y < 68. {
                    self.next();
                    self.table_header(headers, widths);
                }
                let take = ((self.y - 46.) / 12.).floor().max(1.) as usize;
                let take = take.min(height - offset);
                let mut x = 36.;
                for (cell, width) in cells.iter().zip(widths) {
                    for (line, text) in cell.iter().skip(offset).take(take).enumerate() {
                        text_at(
                            &mut self.content,
                            x + 5.,
                            self.y - line as f64 * 12.,
                            9.,
                            text,
                        );
                    }
                    x += width;
                }
                self.y -= take as f64 * 12. + 10.;
                self.content.push_str(&format!(
                    "0.78 0.82 0.81 RG 0.3 w 36 {:.2} m 756 {:.2} l S\n",
                    self.y + 13.,
                    self.y + 13.
                ));
                offset += take;
            }
        }
        self.y -= 8.;
    }
    fn finish(self) {
        self.pages.push(self.content);
    }
}
pub(super) fn shopping_pages(
    p: &Project,
    e: &Estimate,
    s: &WorkshopSummary<'_>,
    pages: &mut Vec<String>,
) {
    let mut w = Writer::new(p, "Shopping summary - quantities to buy", pages);
    w.section(&format!(
        "{} sheets to buy  |  {:.2} board ft in {} new boards",
        s.total_new_sheets, s.new_hardwood_board_feet, s.total_new_boards
    ));
    if s.total_existing_sheets > 0 || s.existing_hardwood_board_feet > 0. {
        w.paragraph(&format!(
            "Already owned and allocated: {} sheet pieces and {:.2} board ft of lumber.",
            s.total_existing_sheets, s.existing_hardwood_board_feet
        ));
    }
    if s.reserve_board_feet > 0. {
        w.paragraph(&format!("Additional estimated milling reserve: {:.2} board ft (confirm physical board sizes before ordering).", s.reserve_board_feet));
    }
    w.paragraph(&match e.purchase_total_cents {
        Some(value) => format!("Estimated purchase total: {}. Scope: {}. Revision {}.", money(p, Some(value)), p.name, p.revision),
        None => format!("INCOMPLETE ESTIMATE - {} blanks not released; {} known purchase subtotal; {} missing prices. The full job total is unavailable. Quantities cover allocated work. Scope: {}.", s.unallocated_blanks, money(p, Some(e.known_purchase_cents)), e.missing_prices.len(), p.name),
    });
    w.paragraph("Buy totals include package contents. Do not add cutting waste again. Lengths are inches; ~ means display rounding. The grouped cut CSV retains exact fabrication sizes.");
    for (title, groups) in [
        ("Sheet goods", &s.sheet_goods),
        ("Solid wood / lumber", &s.hardwood),
    ] {
        w.section(title);
        if groups.is_empty() {
            w.paragraph("No allocated stock in this section. Check unreleased work before treating this as the whole job.");
            continue;
        }
        let rows = groups
            .iter()
            .flat_map(|group| {
                group.purchases.iter().map(move |buy| {
                    let pack_note = if buy.stock.package_quantity > 1
                        && matches!(
                            buy.stock.price_unit,
                            PriceUnit::Each | PriceUnit::Pair | PriceUnit::Set | PriceUnit::Package
                        ) {
                        format!(
                            "\n{} packs of {}; {} spare pieces",
                            buy.line.purchase_quantity,
                            buy.stock.package_quantity,
                            buy.purchased_pieces - buy.allocated_new_pieces
                        )
                    } else {
                        String::new()
                    };
                    let volume = if group.material.kind == MaterialKind::Hardwood {
                        format!(
                            "\n{:.2} board ft",
                            buy.purchased_pieces as f64
                                * group.width.inches()
                                * group.length.inches()
                                * group.thickness.inches()
                                / 144.
                        )
                    } else {
                        String::new()
                    };
                    vec![
                        format!("{}{}", buy.purchased_pieces, volume),
                        format!("{}{}", group.material.name, pack_note),
                        group.thickness.display(),
                        format!("{} x {}", group.width.display(), group.length.display()),
                        buy.existing_pieces.to_string(),
                        if buy.stock.supplier.is_empty() {
                            buy.stock.name.clone()
                        } else {
                            buy.stock.supplier.clone()
                        },
                        money(p, buy.line.purchase_cost_cents),
                    ]
                })
            })
            .collect();
        w.table(
            &[
                "BUY pieces",
                "Material",
                "Thickness",
                "Stock W x L",
                "Owned",
                "Supplier / stock",
                "Line cost",
            ],
            &[100., 178., 68., 105., 45., 122., 102.],
            rows,
        );
    }
    if !s.reserves.is_empty() {
        w.section("Additional milling reserve - estimate only");
        for line in &s.reserves {
            w.paragraph(&format!(
                "Allow +{:.2} board ft - {}. {}. Confirm board sizes before ordering.",
                line.billed_quantity,
                line.name,
                money(p, line.purchase_cost_cents)
            ));
        }
    }
    w.section("Hardware");
    if s.hardware.is_empty() {
        w.paragraph("No released hardware purchases.");
    }
    w.table(
        &["What to buy", "Installed / spare", "Line cost"],
        &[400., 208., 112.],
        s.hardware
            .iter()
            .map(|line| {
                vec![
                    workshop::buy_label(p, line),
                    workshop::line_detail(p, line),
                    money(p, line.purchase_cost_cents),
                ]
            })
            .collect(),
    );
    w.finish();
}
pub(super) fn blank_pages(p: &Project, s: &WorkshopSummary<'_>, pages: &mut Vec<String>) {
    let mut w = Writer::new(p, "Shop cut list - grouped raw blanks", pages);
    w.paragraph(&format!("{} allocated blanks | {} unreleased blanks. Work one material and thickness at a time; matching rip widths are together. Qty is the number allocated to cutting maps, not the whole requested design when work is excluded.", s.allocated_blanks, s.unallocated_blanks));
    w.paragraph("Raw W x L are cut-blank sizes before machining. Finished sizes are listed only when different. Grain runs along the stated raw length unless marked any grain. Stable labels link every blank to its cabinet and map. ~ marks rounded display; use the exact grouped CSV when precision matters.");
    for group in &s.blank_groups {
        w.context = format!(
            "| {} thick | {}",
            group.thickness.display(),
            group.material.name
        );
        w.section(&format!(
            "{} | {} required blank thickness",
            group.material.name,
            group.thickness.display()
        ));
        let mut start = 0;
        while start < group.batches.len() {
            let width = group.batches[start].width;
            let end = group.batches[start..]
                .iter()
                .position(|b| b.width != width)
                .map(|n| start + n)
                .unwrap_or(group.batches.len());
            let batches = &group.batches[start..end];
            w.section(&format!(
                "Rip width {} - {} blanks",
                width.display(),
                batches.iter().map(|b| b.quantity).sum::<u64>()
            ));
            let rows = batches
                .iter()
                .map(|batch| {
                    let finished = if batch.width == batch.finished_width
                        && batch.length == batch.finished_length
                    {
                        "Same as raw".into()
                    } else {
                        format!(
                            "{} x {}",
                            batch.finished_width.display(),
                            batch.finished_length.display()
                        )
                    };
                    let labels = batch
                        .members
                        .iter()
                        .map(|m| {
                            format!(
                                "{} x{} / {} / Label {} / Maps {}",
                                m.part.name,
                                m.quantity,
                                workshop::cabinet_name(p, m.part),
                                m.part.id,
                                m.plan_ids.join(", ")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    vec![
                        batch.quantity.to_string(),
                        format!("{} x {}", batch.width.display(), batch.length.display()),
                        finished,
                        workshop::grain_label(batch.grain, batch.allow_rotation).into(),
                        labels,
                    ]
                })
                .collect();
            w.table(
                &[
                    "Qty",
                    "Raw W x L",
                    "Finished W x L",
                    "Grain / orientation",
                    "Parts / cabinet / labels",
                ],
                &[42., 120., 110., 140., 308.],
                rows,
            );
            start = end;
        }
    }
    if s.blank_groups.is_empty() {
        w.paragraph("No blanks have a feasible stock allocation. Resolve the unreleased work below before cutting.");
    }
    w.finish();
    if !s.uncut.is_empty() {
        let mut w = Writer::new(
            p,
            "Not released for cutting - resolve before building",
            pages,
        );
        w.paragraph("These quantities have no stock allocation. Resolve their design and stock requirements before adding them to the cut batch above.");
        w.table(
            &[
                "Qty",
                "Material / raw size",
                "Part / cabinet / label",
                "Reason",
            ],
            &[42., 160., 230., 288.],
            s.uncut
                .iter()
                .map(|u| {
                    vec![
                        u.quantity.to_string(),
                        format!(
                            "{} / {} x {} x {}",
                            p.material(&u.part.material_id)
                                .map(|m| m.name.as_str())
                                .unwrap_or("Unknown material"),
                            u.part.width.display(),
                            u.part.length.display(),
                            u.part.thickness.display()
                        ),
                        format!(
                            "{} / {} / {}",
                            u.part.name,
                            workshop::cabinet_name(p, u.part),
                            u.part.id
                        ),
                        u.reason.clone(),
                    ]
                })
                .collect(),
        );
        w.finish();
    }
}
pub(super) fn stock_section(
    p: &Project,
    batch: &workshop::StockBatch<'_>,
    pages: &mut Vec<String>,
) {
    let mut w = Writer::new(
        p,
        &format!("Cutting batch - {}", batch.material.name),
        pages,
    );
    w.section(&format!(
        "{} thick | {} x {} stock | {} layouts",
        batch.thickness.display(),
        batch.width.display(),
        batch.length.display(),
        batch.plans.len()
    ));
    w.paragraph("The following maps belong to this material and stock size. Match each numbered blank to its part-label legend. The chosen layout is a bounded guillotine heuristic, not a guaranteed global optimum.");
    w.table(
        &[
            "Map / physical stock",
            "Source",
            "Blanks",
            "Blank yield",
            "Unused area",
        ],
        &[280., 120., 70., 110., 140.],
        batch
            .plans
            .iter()
            .map(|plan| {
                let used = plan
                    .placements
                    .iter()
                    .map(|p| p.width.inches() * p.length.inches())
                    .sum::<f64>();
                let area = plan.width.inches() * plan.length.inches();
                vec![
                    plan.id.clone(),
                    if plan.existing {
                        "Already owned"
                    } else {
                        "New purchase"
                    }
                    .into(),
                    plan.placements.len().to_string(),
                    format!("{:.1}%", used / area * 100.),
                    format!("{:.2} sq ft", plan.waste_area / 144.),
                ]
            })
            .collect(),
    );
    w.paragraph("Unused area includes reusable remnants, trim and saw kerf; it is not all scrap. Yield measures raw blanks divided by the entire stock area.");
    w.finish();
}
pub(super) fn csv_summaries(
    p: &Project,
    s: &WorkshopSummary<'_>,
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut rows = vec![];
    for (kind, description, pieces, existing, new_bf, owned_bf, reserve) in [
        (
            "total_sheet_goods",
            "Total physical sheets to buy",
            s.total_new_sheets,
            s.total_existing_sheets,
            0.,
            0.,
            0.,
        ),
        (
            "total_hardwood",
            "New purchased boards and separately estimated reserve",
            s.total_new_boards,
            s.hardwood.iter().map(|g| g.existing_pieces).sum(),
            s.new_hardwood_board_feet,
            s.existing_hardwood_board_feet,
            s.reserve_board_feet,
        ),
    ] {
        let mut row = vec![String::new(); 17];
        row[0] = kind.into();
        row[7] = description.into();
        row[8] = pieces.to_string();
        row[10] = existing.to_string();
        row[13] = new_bf.to_string();
        row[14] = owned_bf.to_string();
        row[15] = reserve.to_string();
        row[16] = "physical pieces".into();
        rows.push(row);
    }
    for (kind, groups) in [("sheet_goods", &s.sheet_goods), ("lumber", &s.hardwood)] {
        for group in groups {
            for buy in &group.purchases {
                let bf = if group.material.kind == MaterialKind::Hardwood {
                    group.width.inches() * group.length.inches() * group.thickness.inches() / 144.
                } else {
                    0.
                };
                rows.push(vec![
                    kind.into(),
                    group.material.id.clone(),
                    group.material.name.clone(),
                    group.thickness.to_string(),
                    group.width.to_string(),
                    group.length.to_string(),
                    buy.stock.id.clone(),
                    buy.stock.name.clone(),
                    buy.purchased_pieces.to_string(),
                    buy.allocated_new_pieces.to_string(),
                    buy.existing_pieces.to_string(),
                    buy.line.purchase_quantity.to_string(),
                    optional(buy.line.purchase_cost_cents),
                    (bf * buy.purchased_pieces as f64).to_string(),
                    (bf * buy.existing_pieces as f64).to_string(),
                    "0".into(),
                    "physical pieces".into(),
                ]);
            }
        }
    }
    for line in s.hardware.iter().chain(s.reserves.iter()) {
        rows.push(vec![
            line.kind.clone(),
            String::new(),
            line.name.clone(),
            String::new(),
            String::new(),
            String::new(),
            line.id.clone(),
            workshop::buy_label(p, line),
            String::new(),
            line.required.to_string(),
            String::new(),
            line.purchase_quantity.to_string(),
            optional(line.purchase_cost_cents),
            "0".into(),
            "0".into(),
            if line.kind == "estimated_allowance" {
                line.billed_quantity.to_string()
            } else {
                "0".into()
            },
            line.unit.clone(),
        ]);
    }
    write_csv(
        dir,
        "shop-summary.csv",
        vec![
            "section",
            "material_id",
            "material",
            "actual_thickness_in",
            "stock_width_in",
            "stock_length_in",
            "stock_or_product_id",
            "description",
            "physical_pieces_to_buy",
            "new_pieces_allocated_or_required_units",
            "owned_pieces_allocated",
            "priced_units_to_buy",
            "purchase_cost_cents",
            "new_purchase_board_feet",
            "owned_allocated_board_feet",
            "additional_estimated_reserve_board_feet",
            "quantity_unit",
        ],
        rows,
        p,
        out,
    )?;
    let mut rows = vec![];
    for group in &s.blank_groups {
        for batch in &group.batches {
            for member in &batch.members {
                let part = member.part;
                rows.push(vec![
                    "allocated".into(),
                    group.material.id.clone(),
                    group.material.name.clone(),
                    group.thickness.to_string(),
                    batch.width.to_string(),
                    batch.length.to_string(),
                    batch.finished_width.to_string(),
                    batch.finished_length.to_string(),
                    member.quantity.to_string(),
                    workshop::grain_label(batch.grain, batch.allow_rotation).into(),
                    part.id.clone(),
                    part.name.clone(),
                    workshop::cabinet_name(p, part).into(),
                    member.plan_ids.join("; "),
                    String::new(),
                ]);
            }
        }
    }
    for u in &s.uncut {
        let part = u.part;
        rows.push(vec![
            "unreleased".into(),
            part.material_id.clone(),
            p.material(&part.material_id)
                .map(|m| m.name.clone())
                .unwrap_or_default(),
            part.thickness.to_string(),
            part.width.to_string(),
            part.length.to_string(),
            part.finished_width.to_string(),
            part.finished_length.to_string(),
            u.quantity.to_string(),
            workshop::grain_label(part.grain, part.allow_rotation).into(),
            part.id.clone(),
            part.name.clone(),
            workshop::cabinet_name(p, part).into(),
            String::new(),
            u.reason.clone(),
        ]);
    }
    write_csv(
        dir,
        "cut-list-grouped.csv",
        vec![
            "status",
            "material_id",
            "material",
            "actual_thickness_in",
            "raw_width_in",
            "raw_length_in",
            "finished_width_in",
            "finished_length_in",
            "quantity",
            "grain_and_rotation",
            "part_id",
            "part_name",
            "cabinet",
            "cutting_maps",
            "reason_not_released",
        ],
        rows,
        p,
        out,
    )
}

pub(super) fn hardwood_reference(p: &Project, s: &WorkshopSummary<'_>, pages: &mut Vec<String>) {
    if s.hardwood_usage.is_empty() {
        return;
    }
    let mut w = Writer::new(
        p,
        "Hardwood volume reference - purchasing and milling",
        pages,
    );
    w.paragraph("Board feet use cubic inches divided by 144. Finished demand uses finished part sizes; rough blank demand uses raw W x L and rough stock thickness. New selected boards enter the cutting maps; purchased boards can include package spares. Owned boards and extra estimated reserve are separate. This reference does not release excluded work.");
    w.paragraph("Lumber maps use rough stock thickness. Mill to the schedule's required part thickness and follow each part's machining notes before assembly.");
    w.table(
        &[
            "Material",
            "Finished BF",
            "Rough BF",
            "New selected BF",
            "Owned BF",
            "New bought BF",
            "Extra reserve BF",
        ],
        &[190., 75., 75., 100., 80., 100., 100.],
        s.hardwood_usage
            .iter()
            .map(|u| {
                vec![
                    u.material.name.clone(),
                    format!("{:.3}", u.demand.finished_board_feet),
                    format!("{:.3}", u.demand.rough_required_board_feet),
                    format!("{:.3}", u.new_selected_board_feet),
                    format!("{:.3}", u.existing_board_feet),
                    format!("{:.3}", u.new_purchased_board_feet),
                    format!("{:.3}", u.reserve_board_feet),
                ]
            })
            .collect(),
    );
    w.finish();
}

/// A compact, named front view index before the manufacturing lists.
pub(super) fn cabinet_overview(p: &Project, d: &Design, pages: &mut Vec<String>) {
    let cabinets: Vec<_> = p
        .rooms
        .iter()
        .flat_map(|room| {
            room.runs
                .iter()
                .flat_map(move |run| run.cabinets.iter().map(move |cabinet| (room, run, cabinet)))
        })
        .collect();
    for (sheet, chunk) in cabinets.chunks(4).enumerate() {
        let mut c = page(
            p,
            &format!("Cabinet names and front elevations - {}", sheet + 1),
        );
        text_at(
            &mut c,
            36.,
            532.,
            9.,
            "Match these names and cabinet labels to the grouped cut list. Front views show the planned drawers and doors.",
        );
        for (index, (room, run, cabinet)) in chunk.iter().enumerate() {
            let x = 36. + (index % 2) as f64 * 366.;
            let top = 513. - (index / 2) as f64 * 232.;
            c.push_str(&format!(
                "0.95 0.96 0.95 rg 0.77 0.82 0.80 RG {x:.2} {:.2} 354 222 re B\n",
                top - 222.
            ));
            overview_text(&mut c, x + 8., top - 17., 12., &cabinet.name, 52, 2);
            overview_text(
                &mut c,
                x + 8.,
                top - 47.,
                8.,
                &format!("{} / {} / face {}", room.name, run.name, cabinet.row + 1),
                78,
                1,
            );
            overview_text(
                &mut c,
                x + 8.,
                top - 61.,
                9.,
                &format!(
                    "W {} x H {} x D {}",
                    cabinet.width.display(),
                    cabinet.height.display(),
                    cabinet.depth.display()
                ),
                68,
                1,
            );
            let mut scene = drawing::cabinet_scene(p, d, &cabinet.id, View::Front, None, false);
            scene
                .shapes
                .retain(|shape| !matches!(shape, Shape::Text { .. }));
            scene_in(&mut c, &scene, [x + 8., top - 69., 338., 130.]);
            overview_text(
                &mut c,
                x + 8.,
                top - 213.,
                7.,
                &format!("Cabinet label: {}", cabinet.id),
                90,
                1,
            );
        }
        pages.push(c);
    }
}
fn overview_text(
    c: &mut String,
    x: f64,
    y: f64,
    size: f64,
    text: &str,
    width: usize,
    limit: usize,
) {
    // An ASCII Helvetica glyph can be slightly wider than one em (@).
    // Use a conservative width bound so wide names cannot enter the next card.
    let width = width.min((338. / (size * 1.02)).floor().max(4.) as usize);
    let lines = wrap(&plain(text), width);
    for (i, line) in lines.iter().take(limit).enumerate() {
        let shown = if i + 1 == limit && lines.len() > limit {
            format!("{}...", &line[..line.len().min(width.saturating_sub(3))])
        } else {
            line.clone()
        };
        text_at(c, x, y - i as f64 * (size + 2.), size, &shown);
    }
}
