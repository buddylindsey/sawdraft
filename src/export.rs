use crate::{
    cutting::{CutAxis, CutPlan},
    drawing::{self, Scene, Shape, View},
    estimate::Estimate,
    model::*,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
fn csv(value: impl ToString) -> String {
    let s = value.to_string();
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}
fn row(values: Vec<String>) -> String {
    values.into_iter().map(csv).collect::<Vec<_>>().join(",") + "\r\n"
}
fn prefix(p: &Project, values: Vec<String>) -> Vec<String> {
    let mut a = vec![p.id.clone(), p.revision.to_string()];
    a.extend(values);
    a
}
fn write_csv(
    dir: &Path,
    name: &str,
    header: Vec<&str>,
    rows: Vec<Vec<String>>,
    p: &Project,
    out: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let mut headers = vec!["project_id", "revision"];
    headers.extend(header);
    let mut data = row(headers.iter().map(|s| s.to_string()).collect());
    for r in rows {
        data.push_str(&row(prefix(p, r)));
    }
    let path = dir.join(name);
    fs::write(&path, data).map_err(|e| format!("{}: {e}", path.display()))?;
    out.push(path);
    Ok(())
}
fn optional(v: Option<i64>) -> String {
    v.map(|v| v.to_string()).unwrap_or_else(|| "unknown".into())
}
fn status(p: &Part, c: &CutPlan) -> &'static str {
    if !p.ready {
        "provisional"
    } else if c.exclusions.iter().any(|e| e.part_id == p.id) {
        "excluded_or_partial"
    } else {
        "ready"
    }
}
fn plain(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c == '≈' {
                '~'
            } else if c == '×' {
                'x'
            } else if matches!(c, '—' | '–' | '−') {
                '-'
            } else if c == '·' {
                '|'
            } else if c == '→' {
                '>'
            } else if c.is_ascii() && (!c.is_control() || matches!(c, '\t' | '\n' | '\r')) {
                c
            } else {
                '?'
            }
        })
        .collect()
}
fn pdf_escape(s: &str) -> String {
    plain(s)
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}
fn text_at(content: &mut String, x: f64, y: f64, size: f64, s: &str) {
    content.push_str(&format!(
        "0.12 0.18 0.20 rg BT /F1 {size:.2} Tf {x:.2} {y:.2} Td ({}) Tj ET\n",
        pdf_escape(s)
    ));
}
fn wrap(s: &str, n: usize) -> Vec<String> {
    let mut lines = vec![];
    for raw in s.lines() {
        let mut current = String::new();
        for word in raw.split_whitespace() {
            if current.len() + word.len() + 1 > n && !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            if word.len() > n {
                for chunk in word.as_bytes().chunks(n) {
                    if !current.is_empty() {
                        lines.push(std::mem::take(&mut current));
                    }
                    lines.push(String::from_utf8_lossy(chunk).into());
                }
            } else {
                if !current.is_empty() {
                    current.push(' ');
                }
                current.push_str(word);
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}
fn page(p: &Project, title: &str) -> String {
    let mut c = String::new();
    let title = plain(title);
    let shown_title = if title.len() > 110 {
        format!("{}...", &title[..107])
    } else {
        title
    };
    let title_size = (720. / (shown_title.len().max(1) as f64 * 0.54)).min(17.);
    text_at(&mut c, 36., 575., title_size, &shown_title);
    let metadata = format!(
        "{} | project {} | revision {} | inches | verify scale: drawings are not templates",
        p.name, p.id, p.revision
    );
    let meta_size = (720. / (plain(&metadata).len().max(1) as f64 * 0.51)).min(9.);
    text_at(&mut c, 36., 555., meta_size, &metadata);
    c.push_str("0.2 0.4 0.4 RG 0.6 w 36 546 m 756 546 l S\n");
    c
}
fn table_pages(p: &Project, title: &str, lines: Vec<String>, pages: &mut Vec<String>) {
    let mut c = page(p, title);
    let mut y = 526.;
    let mut continuation = 0;
    for raw in lines {
        for line in wrap(&plain(&raw), 112) {
            if y < 40. {
                pages.push(c);
                continuation += 1;
                c = page(p, &format!("{title} - continued {continuation}"));
                y = 526.;
            }
            text_at(&mut c, 36., y, 9., &line);
            y -= 13.;
        }
    }
    pages.push(c);
}
fn rgb(hex: &str) -> (f64, f64, f64) {
    if hex.len() == 7
        && hex.starts_with('#')
        && let Ok(n) = u32::from_str_radix(&hex[1..], 16)
    {
        return (
            ((n >> 16) & 255) as f64 / 255.,
            ((n >> 8) & 255) as f64 / 255.,
            (n & 255) as f64 / 255.,
        );
    }
    (0.15, 0.25, 0.3)
}
fn colors(c: &mut String, fill: &str, stroke: &str) {
    let (r, g, b) = rgb(fill);
    let (sr, sg, sb) = rgb(stroke);
    c.push_str(&format!(
        "{r:.3} {g:.3} {b:.3} rg {sr:.3} {sg:.3} {sb:.3} RG\n"
    ));
}
fn scene_page(p: &Project, title: &str, scene: &Scene, pages: &mut Vec<String>) {
    let mut c = page(p, title);
    let scale = (710. / scene.width.max(1.)).min(485. / scene.height.max(1.));
    let ox = 36. + (710. - scene.width * scale) / 2.;
    text_at(
        &mut c,
        36.,
        535.,
        7.,
        "Drawing labels marked ~ are display approximations. Use exact CSV cut dimensions and verified hardware rules for fabrication.",
    );
    let top = 522.;
    let xy = |x: f64, y: f64| (ox + x * scale, top - y * scale);
    c.push_str("0.45 w\n");
    for shape in &scene.shapes {
        match shape {
            Shape::Rect { x, y, w, h, .. } => {
                let mut operation = "B";
                if let Shape::Rect { fill, stroke, .. } = shape {
                    colors(&mut c, fill, stroke);
                    operation = if fill == "none" {
                        if stroke == "none" { "n" } else { "S" }
                    } else if stroke == "none" {
                        "f"
                    } else {
                        "B"
                    };
                }
                let (px, py) = xy(*x, *y + *h);
                c.push_str(&format!(
                    "{px:.2} {py:.2} {:.2} {:.2} re {operation}\n",
                    w * scale,
                    h * scale
                ));
            }
            Shape::Polygon {
                points,
                fill,
                stroke,
                ..
            } => {
                colors(&mut c, fill, stroke);
                if let Some(first) = points.first() {
                    let (x, y) = xy(first[0], first[1]);
                    c.push_str(&format!("{x:.2} {y:.2} m "));
                    for q in points.iter().skip(1) {
                        let (x, y) = xy(q[0], q[1]);
                        c.push_str(&format!("{x:.2} {y:.2} l "));
                    }
                    c.push_str("h B\n");
                }
            }
            Shape::Line {
                x1,
                y1,
                x2,
                y2,
                stroke,
            } => {
                let (r, g, b) = rgb(stroke);
                let (x1, y1) = xy(*x1, *y1);
                let (x2, y2) = xy(*x2, *y2);
                c.push_str(&format!(
                    "{r:.3} {g:.3} {b:.3} RG {x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S\n"
                ));
            }
            Shape::Circle {
                x,
                y,
                r,
                fill,
                stroke,
            } => {
                colors(&mut c, fill, stroke);
                let (x, y) = xy(*x, *y);
                let r = r * scale;
                let k = r * 0.5522847498;
                c.push_str(&format!("{:.2} {y:.2} m {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c {:.2} {:.2} {:.2} {:.2} {x:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {y:.2} c B\n",x+r,x+r,y+k,x+k,y+r,y+r,x-k,y+r,x-r,y+k,x-r,x-r,y-k,x-k,y-r,y-r,x+k,y-r,x+r,y-k,x+r));
            }
            Shape::Text {
                x, y, text, size, ..
            } => {
                let (px, py) = xy(*x, *y);
                let available = (scene.width - x).max(1.) * scale;
                let font = (size * scale)
                    .clamp(5., 11.)
                    .min(available / (plain(text).len().max(1) as f64 * 0.50));
                text_at(&mut c, px, py, font.max(3.5), text);
            }
        }
    }
    pages.push(c);
}
fn pdf(pages: &[String]) -> Vec<u8> {
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        String::new(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".into(),
    ];
    let mut kids = vec![];
    for (i, source) in pages.iter().enumerate() {
        let mut source = source.clone();
        text_at(
            &mut source,
            700.,
            20.,
            8.,
            &format!("Page {} / {}", i + 1, pages.len()),
        );
        let content_id = objects.len() + 1;
        objects.push(format!(
            "<< /Length {} >>\nstream\n{}endstream",
            source.len(),
            source
        ));
        let page_id = objects.len() + 1;
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 792 612] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"));
        kids.push(format!("{page_id} 0 R"));
    }
    objects[1] = format!(
        "<< /Type /Pages /Count {} /Kids [{}] >>",
        pages.len(),
        kids.join(" ")
    );
    let mut data = b"%PDF-1.4\n".to_vec();
    let mut offsets = vec![0];
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(data.len());
        data.extend(format!("{} 0 obj\n{}\nendobj\n", i + 1, obj).as_bytes());
    }
    let xref = data.len();
    data.extend(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for off in offsets.iter().skip(1) {
        data.extend(format!("{off:010} 00000 n \n").as_bytes());
    }
    data.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    data
}
mod scoped;
mod shop;
pub use scoped::{ReportScope, export_allocation, export_scoped_plan};
/// Full shop output remains available to CLI and existing callers.
pub fn export_all(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    export_all_with_options(p, d, cuts, e, dir, true)
}
/// Export current shared calculations; detailed part/machining pages are an explicit choice.
pub fn export_all_with_options(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    dir: &Path,
    detailed_parts: bool,
) -> Result<Vec<PathBuf>, String> {
    if cuts.project_id != p.id
        || e.project_id != p.id
        || cuts.revision != p.revision
        || e.revision != p.revision
    {
        return Err("Refusing export: design reports do not match project/revision".into());
    }
    fs::create_dir_all(dir).map_err(|e| format!("Create export directory: {e}"))?;
    let mut out = vec![];
    let workshop = crate::workshop::summarize(p, d, cuts, e);
    shop::csv_summaries(p, &workshop, dir, &mut out)?;
    let part_rows = |ready_only: bool| {
        d.parts
            .iter()
            .filter(|part| !ready_only || status(part, cuts) == "ready")
            .map(|part| {
                vec![
                    part.id.clone(),
                    part.cabinet_id.clone(),
                    part.run_id.clone(),
                    part.room_id.clone(),
                    part.name.clone(),
                    part.material_id.clone(),
                    part.quantity.to_string(),
                    part.width.to_string(),
                    part.length.to_string(),
                    part.thickness.to_string(),
                    part.finished_width.to_string(),
                    part.finished_length.to_string(),
                    status(part, cuts).into(),
                    format!("{:?}", part.grain),
                    part.allow_rotation.to_string(),
                    part.assembly_step.to_string(),
                    part.notes.join("; "),
                ]
            })
            .collect()
    };
    let headers = vec![
        "part_id",
        "cabinet_id",
        "run_id",
        "room_id",
        "name",
        "material_id",
        "quantity",
        "raw_width",
        "raw_length",
        "actual_thickness",
        "finished_width",
        "finished_length",
        "status",
        "grain",
        "rotation_allowed",
        "assembly_step",
        "notes",
    ];
    write_csv(
        dir,
        "parts-all.csv",
        headers.clone(),
        part_rows(false),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "parts-ready.csv",
        headers,
        part_rows(true),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "purchases.csv",
        vec![
            "item_id",
            "kind",
            "name",
            "priced_unit",
            "required",
            "purchase_units",
            "existing_stock_pieces",
            "leftover",
            "billed_quantity",
            "unit_price_cents",
            "purchase_cost_cents",
            "consumed_cost_cents",
            "note",
        ],
        e.lines
            .iter()
            .map(|l| {
                vec![
                    l.id.clone(),
                    l.kind.clone(),
                    l.name.clone(),
                    l.unit.clone(),
                    l.required.to_string(),
                    l.purchase_quantity.to_string(),
                    l.existing_quantity.to_string(),
                    l.leftover.to_string(),
                    l.billed_quantity.to_string(),
                    optional(l.unit_price_cents),
                    optional(l.purchase_cost_cents),
                    optional(l.consumed_cost_cents),
                    l.note.clone(),
                ]
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "materials.csv",
        vec![
            "material_id",
            "name",
            "ready_raw_square_feet",
            "provisional_square_feet",
            "finished_board_feet",
            "rough_required_board_feet",
            "selected_stock_board_feet",
            "estimated_purchase_board_feet",
            "allowance_percent",
        ],
        e.materials
            .iter()
            .map(|m| {
                vec![
                    m.material_id.clone(),
                    m.name.clone(),
                    m.raw_square_feet.to_string(),
                    m.provisional_square_feet.to_string(),
                    m.finished_board_feet.to_string(),
                    m.rough_required_board_feet.to_string(),
                    m.selected_stock_board_feet.to_string(),
                    m.estimated_purchase_board_feet.to_string(),
                    m.allowance_percent.to_string(),
                ]
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "hardware.csv",
        vec![
            "hardware_id",
            "cabinet_id",
            "quantity_configured_product_units",
            "purpose",
            "status",
        ],
        d.hardware
            .iter()
            .map(|h| {
                vec![
                    h.hardware_id.clone(),
                    h.cabinet_id.clone(),
                    h.quantity.to_string(),
                    h.purpose.clone(),
                    if h.ready { "ready" } else { "provisional" }.into(),
                ]
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "costs.csv",
        vec![
            "scope",
            "scope_id",
            "name",
            "known_purchase_cents",
            "complete_purchase_cents",
            "currency",
            "allocation_note",
        ],
        e.scopes
            .iter()
            .map(|s| {
                vec![
                    s.scope.clone(),
                    s.id.clone(),
                    s.name.clone(),
                    s.known_purchase_cents.to_string(),
                    optional(s.purchase_total_cents),
                    p.currency.clone(),
                    "Allocated share of project purchases; do not round or repurchase per cabinet"
                        .into(),
                ]
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "exclusions.csv",
        vec!["part_id", "quantity", "reason"],
        cuts.exclusions
            .iter()
            .map(|x| vec![x.part_id.clone(), x.quantity.to_string(), x.reason.clone()])
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "issues.csv",
        vec!["entity_id", "severity", "field", "message"],
        d.issues
            .iter()
            .map(|i| {
                vec![
                    i.entity_id.clone(),
                    format!("{:?}", i.severity),
                    i.field.clone(),
                    i.message.clone(),
                ]
            })
            .chain(
                cuts.issues
                    .iter()
                    .chain(&e.issues)
                    .map(|s| vec![p.id.clone(), "report".into(), "".into(), s.clone()]),
            )
            .collect(),
        p,
        &mut out,
    )?;
    let plans: Vec<_> = workshop
        .stock_batches
        .iter()
        .flat_map(|batch| batch.plans.iter().copied())
        .collect();
    write_csv(
        dir,
        "cut-layouts.csv",
        vec![
            "stock_plan_id",
            "stock_id",
            "material_id",
            "existing",
            "part_id",
            "instance",
            "x",
            "y",
            "width",
            "length",
            "rotated",
        ],
        plans
            .iter()
            .flat_map(|s| {
                s.placements.iter().map(move |part| {
                    vec![
                        s.id.clone(),
                        s.stock_id.clone(),
                        s.material_id.clone(),
                        s.existing.to_string(),
                        part.part_id.clone(),
                        part.instance.to_string(),
                        part.x.to_string(),
                        part.y.to_string(),
                        part.width.to_string(),
                        part.length.to_string(),
                        part.rotated.to_string(),
                    ]
                })
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "cut-sequence.csv",
        vec![
            "stock_plan_id",
            "step",
            "axis",
            "kerf_start_position",
            "line_start",
            "line_end",
            "kerf",
            "source_panel_x",
            "source_panel_y",
            "source_panel_width",
            "source_panel_length",
            "instruction",
        ],
        plans
            .iter()
            .flat_map(|s| {
                s.cuts.iter().map(move |cut| {
                    vec![
                        s.id.clone(),
                        cut.step.to_string(),
                        format!("{:?}", cut.axis),
                        cut.position.to_string(),
                        cut.start.to_string(),
                        cut.end.to_string(),
                        cut.kerf.to_string(),
                        cut.panel.x.to_string(),
                        cut.panel.y.to_string(),
                        cut.panel.width.to_string(),
                        cut.panel.length.to_string(),
                        cut.note.clone(),
                    ]
                })
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "leftovers.csv",
        vec![
            "stock_plan_id",
            "material_id",
            "thickness",
            "x",
            "y",
            "width",
            "length",
            "physical_state",
        ],
        plans
            .iter()
            .flat_map(|s| {
                s.leftovers.iter().map(move |r| {
                    vec![
                        s.id.clone(),
                        s.material_id.clone(),
                        s.thickness.to_string(),
                        r.x.to_string(),
                        r.y.to_string(),
                        r.width.to_string(),
                        r.length.to_string(),
                        "planned remainder; not yet an available saved offcut".into(),
                    ]
                })
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "labels.csv",
        vec![
            "part_id",
            "instance",
            "cabinet_id",
            "name",
            "raw_width",
            "raw_length",
            "thickness",
            "status",
        ],
        d.parts
            .iter()
            .flat_map(|part| {
                (1..=part.quantity).map(move |i| {
                    vec![
                        part.id.clone(),
                        i.to_string(),
                        part.cabinet_id.clone(),
                        part.name.clone(),
                        part.width.to_string(),
                        part.length.to_string(),
                        part.thickness.to_string(),
                        status(part, cuts).into(),
                    ]
                })
            })
            .collect(),
        p,
        &mut out,
    )?;
    let mut pages = vec![];
    shop::shopping_pages(p, e, &workshop, &mut pages);
    shop::blank_pages(p, &workshop, &mut pages);
    let mut summary = vec![format!("{} - revision {}. {} allocated blanks; {} unreleased blanks.", p.name, p.revision, workshop.allocated_blanks, workshop.unallocated_blanks), "Review these checks before buying or cutting. The preceding summary covers allocated work only when the plan is incomplete. Printed diagrams are explanatory, not full-size machining templates.".into()];
    summary.extend(
        e.missing_prices
            .iter()
            .map(|s| format!("MISSING PRICE: {s}")),
    );
    summary.extend(e.issues.iter().map(|s| format!("ISSUE: {s}")));
    summary.extend(
        d.issues
            .iter()
            .map(|i| format!("{:?} {}: {}", i.severity, i.entity_id, i.message)),
    );
    summary.extend(
        cuts.exclusions
            .iter()
            .map(|x| format!("EXCLUDED {} x{}: {}", x.part_id, x.quantity, x.reason)),
    );
    table_pages(p, "Pricing and construction checks", summary, &mut pages);
    let mut batch_index = 0;
    for stock in plans {
        if let Some(batch) = workshop.stock_batches.get(batch_index)
            && batch
                .plans
                .first()
                .is_some_and(|first| first.id == stock.id)
        {
            shop::stock_section(p, batch, &mut pages);
            batch_index += 1;
        }
        let mut scene = Scene::new(stock.width.inches() + 10., stock.length.inches() + 10.);
        scene.rect(
            5.,
            5.,
            stock.width.inches(),
            stock.length.inches(),
            String::new(),
            None,
            "#f3efe7",
        );
        for (index, part) in stock.placements.iter().enumerate() {
            scene.rect(
                5. + part.x.inches(),
                5. + stock.length.inches() - part.y.inches() - part.length.inches(),
                part.width.inches(),
                part.length.inches(),
                format!("{}", index + 1),
                Some(part.part_id.clone()),
                "#e2d2b4",
            );
            scene.text(
                5. + part.x.inches() + part.width.inches() / 2.,
                5. + stock.length.inches() - part.y.inches() - part.length.inches() / 2.,
                format!("{}", index + 1),
                (part.width.inches().min(part.length.inches()) * 0.7).clamp(0.7, 2.5),
            );
        }
        scene.text(
            5.,
            stock.length.inches() + 8.,
            "(0,0) reference at lower left; numbered blanks map to sequence labels",
            1.0,
        );
        for cut in &stock.cuts {
            match cut.axis {
                CutAxis::Rip => scene.line(
                    5. + cut.position.inches(),
                    5. + stock.length.inches() - cut.start.inches(),
                    5. + cut.position.inches(),
                    5. + stock.length.inches() - cut.end.inches(),
                ),
                CutAxis::Crosscut => scene.line(
                    5. + cut.start.inches(),
                    5. + stock.length.inches() - cut.position.inches(),
                    5. + cut.end.inches(),
                    5. + stock.length.inches() - cut.position.inches(),
                ),
            }
        }
        scene_page(
            p,
            &format!(
                "Cut layout {} | {} | {} x {} x {} | {}",
                stock.id,
                stock.material_id,
                stock.width,
                stock.length,
                stock.thickness,
                if stock.existing {
                    "existing stock"
                } else {
                    "new purchase"
                }
            ),
            &scene,
            &mut pages,
        );
        let mut lines = vec![format!(
            "Stock {} / {}. Every cut is a straight full cut across the named current panel. Position is the start of the kerf, measured from the original lower-left stock reference. Preserve reference labels after each cut. Blank limits: {} x {}. Large raw stock may be broken down before final handling.",
            stock.id, stock.stock_id, p.cutting.max_panel_width, p.cutting.max_panel_length
        )];
        lines.extend(stock.cuts.iter().map(|c| {
            format!(
                "{}. {:?} at {}; line {} to {}; kerf {}; current panel ({}, {}) {} x {}. {}",
                c.step,
                c.axis,
                c.position,
                c.start,
                c.end,
                c.kerf,
                c.panel.x,
                c.panel.y,
                c.panel.width,
                c.panel.length,
                c.note
            )
        }));
        lines.extend(stock.placements.iter().enumerate().map(|(i, part)| {
            format!(
                "Layout {} = {} / {} / LABEL {} #{}: {} x {} at ({}, {}); rotation {}",
                i + 1,
                d.parts
                    .iter()
                    .find(|p| p.id == part.part_id)
                    .map(|p| p.name.as_str())
                    .unwrap_or("Blank"),
                d.parts
                    .iter()
                    .find(|part_def| part_def.id == part.part_id)
                    .map(|part_def| crate::workshop::cabinet_name(p, part_def))
                    .unwrap_or("Run component"),
                part.part_id,
                part.instance,
                part.width,
                part.length,
                part.x,
                part.y,
                part.rotated
            )
        }));
        lines.extend(stock.leftovers.iter().map(|r|format!("Planned reusable remainder {} x {} at ({}, {}); do not add to physical stock until cut.",r.width,r.length,r.x,r.y)));
        table_pages(
            p,
            &format!("Executable cutting sequence: {}", stock.id),
            lines,
            &mut pages,
        );
    }
    for room in &p.rooms {
        scene_page(
            p,
            &format!("Room plan: {}", room.name),
            &drawing::plan_scene(p, d, &room.id, None, true),
            &mut pages,
        );
        for run in &room.runs {
            for row in 0..=if run.kind == RunKind::Island { 1 } else { 0 } {
                scene_page(
                    p,
                    &format!("Elevation: {} / {} / face {}", room.name, run.name, row + 1),
                    &drawing::elevation_scene(p, d, &run.id, row, None, true),
                    &mut pages,
                );
            }
            for cabinet in &run.cabinets {
                let views = if detailed_parts {
                    View::ALL.to_vec()
                } else {
                    vec![View::Front, View::Section]
                };
                for view in views {
                    scene_page(
                        p,
                        &format!("{} | {} | {}", cabinet.name, cabinet.id, view.label()),
                        &drawing::cabinet_scene(p, d, &cabinet.id, view, None, true),
                        &mut pages,
                    );
                }
                let mut notes = vec![format!(
                    "Cabinet {}: {} wide x {} high x {} deep to frame plane",
                    cabinet.id, cabinet.width, cabinet.height, cabinet.depth
                )];
                if let Some(a) = d.assemblies.iter().find(|a| a.cabinet_id == cabinet.id) {
                    notes.extend(
                        a.steps
                            .iter()
                            .enumerate()
                            .map(|(i, s)| format!("{}. {s}", i + 1)),
                    );
                }
                for part in d.parts.iter().filter(|part| {
                    part.cabinet_id == cabinet.id || part.shared_with.contains(&cabinet.id)
                }) {
                    notes.push(format!(
                        "Step {} | {} x{} {} | {} | raw {} x {} x {} | finished {} x {} | {}",
                        part.assembly_step,
                        part.id,
                        part.quantity,
                        part.name,
                        status(part, cuts),
                        part.width,
                        part.length,
                        part.thickness,
                        part.finished_width,
                        part.finished_length,
                        if detailed_parts {
                            part.notes.join("; ")
                        } else {
                            String::new()
                        }
                    ));
                }
                table_pages(
                    p,
                    &format!("Assembly and parts: {}", cabinet.name),
                    notes,
                    &mut pages,
                );
            }
        }
    }
    if detailed_parts {
        for part in &d.parts {
            scene_page(
                p,
                &format!("Part {} | {} | {}", part.id, part.name, status(part, cuts)),
                &drawing::part_scene(p, d, &part.id, true),
                &mut pages,
            );
            if !part.machining.is_empty() {
                table_pages(
                    p,
                    &format!("Machining: {}", part.id),
                    part.machining
                        .iter()
                        .map(|m| {
                            format!(
                                "{} | face {} | x {} y {} | width {} length {} depth {} | {}",
                                m.kind, m.face, m.x, m.y, m.width, m.length, m.depth, m.note
                            )
                        })
                        .collect(),
                    &mut pages,
                );
            }
        }
    }
    shop::hardwood_reference(p, &workshop, &mut pages);
    table_pages(p, "Cost allocation reference - not separate orders", e.scopes.iter().map(|scope| format!("{} / {}: {}. Shared project stock and package allocation only; do not buy again.", scope.scope, scope.name, scope.purchase_total_cents.map(|value| format!("{} {:.2}", p.currency, value as f64 / 100.)).unwrap_or_else(|| format!("{} {:.2} known share; incomplete", p.currency, scope.known_purchase_cents as f64 / 100.)))).collect(), &mut pages);
    let path = dir.join(format!("workshop-revision-{}.pdf", p.revision));
    fs::write(&path, pdf(&pages)).map_err(|e| format!("{}: {e}", path.display()))?;
    out.push(path);
    Ok(out)
}
