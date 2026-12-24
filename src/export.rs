use crate::{
    application::{PurchaseBasis, ReportSource},
    cutting::CutPlan,
    drawing::{self, Scene, Shape, View},
    estimate::Estimate,
    model::*,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Cooperative cancellation with a strict publication commit point. Cancellation and
/// rename take the same lock, so a cancelled task cannot publish afterward.
#[derive(Clone, Default)]
pub struct PublicationControl(Arc<Mutex<PublicationState>>);
#[derive(Default)]
struct PublicationState {
    cancelled: bool,
    committed: bool,
    claimed: bool,
}
impl PublicationControl {
    fn begin(&self) -> Result<(), String> {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.claimed {
            return Err("Export control has already been used.".into());
        }
        if state.cancelled {
            return Err("Export cancelled before publication.".into());
        }
        state.claimed = true;
        Ok(())
    }
    pub fn cancel(&self) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.committed {
            return false;
        }
        state.cancelled = true;
        true
    }
    pub(crate) fn checkpoint(&self) -> Result<(), String> {
        if self.0.lock().unwrap_or_else(|e| e.into_inner()).cancelled {
            Err("Export cancelled before publication.".into())
        } else {
            Ok(())
        }
    }
    fn commit(&self, staging: &Path, published: &Path) -> Result<(), String> {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.cancelled {
            return Err("Export cancelled before publication.".into());
        }
        fs::rename(staging, published)
            .map_err(|error| format!("Publish complete report packet: {error}"))?;
        state.committed = true;
        Ok(())
    }
}
#[cfg(test)]
thread_local! {
    static FAIL_TEST_WRITE: std::cell::RefCell<Option<(String, usize)>> = const { std::cell::RefCell::new(None) };
}

fn write_file(path: &Path, data: impl AsRef<[u8]>) -> Result<(), String> {
    #[cfg(test)]
    let injected_failure = FAIL_TEST_WRITE.with(|state| {
        let mut state = state.borrow_mut();
        let Some((name, remaining)) = state.as_mut() else {
            return false;
        };
        if path
            .file_name()
            .is_some_and(|file| file.to_string_lossy().contains(name.as_str()))
        {
            *remaining -= 1;
            if *remaining == 0 {
                *state = None;
                return true;
            }
        }
        false
    });
    #[cfg(not(test))]
    let injected_failure = false;
    if injected_failure {
        return Err(format!("{}: injected report write failure", path.display()));
    }
    fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}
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
    write_file(&path, data)?;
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
    s.chars()
        .map(|ch| match ch {
            '€' => "\\200".into(),
            '£' => "\\243".into(),
            '\\' => "\\\\".into(),
            '(' => "\\(".into(),
            ')' => "\\)".into(),
            other => plain(&other.to_string()),
        })
        .collect()
}

fn text_at(content: &mut String, x: f64, y: f64, size: f64, s: &str) {
    content.push_str(&format!(
        "0.15 0.15 0.15 rg BT /F1 {size:.2} Tf {x:.2} {y:.2} Td ({}) Tj ET\n",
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
// Conservative ASCII advances keep long identifiers legible without shrinking titles to tiny type.
fn heading_advance(c: char, size: f64) -> f64 {
    (if c == ' ' {
        0.278
    } else if c.is_ascii_digit() {
        0.556
    } else if c.is_ascii_uppercase() {
        0.944
    } else if c.is_ascii_lowercase() {
        0.833
    } else {
        1.1
    }) * size
}
fn bounded_heading(value: &str, size: f64, width: f64) -> String {
    let advance = |c| heading_advance(c, size);
    let value = plain(value);
    if value.chars().map(advance).sum::<f64>() <= width {
        return value;
    }
    let mut used = 0.;
    let mut shown = String::new();
    let limit = (width - 3. * advance('.')).max(0.);
    for c in value.chars() {
        let next = advance(c);
        if used + next > limit {
            break;
        }
        shown.push(c);
        used += next;
    }
    shown.push_str("...");
    shown
}
fn page(p: &Project, title: &str) -> String {
    let mut c = String::new();
    let shown_title = bounded_heading(title, 17., 720.);
    text_at(&mut c, 36., 575., 17., &shown_title);
    let context = format!(
        " | revision {} | snapshot | drawings are not full-size templates",
        p.revision
    );
    let reserved = context.chars().map(|c| heading_advance(c, 9.)).sum::<f64>();
    let metadata = format!(
        "{}{}",
        bounded_heading(&p.name, 9., (720. - reserved).max(0.)),
        context
    );
    text_at(&mut c, 36., 555., 9., &metadata);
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
    text_at(
        &mut c,
        36.,
        535.,
        7.,
        "Drawing labels marked ~ are display approximations. Use exact CSV cut dimensions and verified hardware rules for fabrication.",
    );
    scene_in(&mut c, scene, [36., 522., 710., 485.]);
    pages.push(c);
}
/// Draw the same vector scene into a full page or a clipped overview card.
fn scene_in(c: &mut String, scene: &Scene, bounds: [f64; 4]) {
    let [left, top, width, height] = bounds;
    let scale = (width / scene.width.max(1.)).min(height / scene.height.max(1.));
    let ox = left + (width - scene.width * scale) / 2.;
    let xy = |x: f64, y: f64| (ox + x * scale, top - y * scale);
    c.push_str(&format!(
        "q {left:.2} {:.2} {width:.2} {height:.2} re W n\n",
        top - height
    ));
    c.push_str("0.45 w\n");
    for shape in &scene.shapes {
        match shape {
            Shape::Rect { x, y, w, h, .. } => {
                let mut operation = "B";
                if let Shape::Rect { fill, stroke, .. } = shape {
                    colors(c, fill, stroke);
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
                colors(c, fill, stroke);
                if let Some(first) = points.first() {
                    let (x, y) = xy(first[0], first[1]);
                    c.push_str(&format!("{x:.2} {y:.2} m "));
                    for q in points.iter().skip(1) {
                        let (x, y) = xy(q[0], q[1]);
                        c.push_str(&format!("{x:.2} {y:.2} l "));
                    }
                    c.push_str(if stroke == "none" {
                        if fill == "none" { "h n\n" } else { "h f\n" }
                    } else if fill == "none" {
                        "h S\n"
                    } else {
                        "h B\n"
                    });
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
                colors(c, fill, stroke);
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
                text_at(c, px, py, font.max(3.5), text);
            }
        }
    }
    c.push_str("Q\n");
}
fn pdf(pages: &[String]) -> Vec<u8> {
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        String::new(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"
            .into(),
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
mod material_description;
mod scoped;
mod shop;
use material_description::MaterialDescriptions;
mod visual;
/// Full shop output from one accepted Session snapshot.
pub fn export_all(source: &ReportSource, dir: &Path) -> Result<Vec<PathBuf>, String> {
    export_all_with_options(source, dir, false)
}
/// Export a complete immutable report source into a newly published packet directory.
pub fn export_all_with_options(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
) -> Result<Vec<PathBuf>, String> {
    export_all_with_control(source, dir, detailed_parts, &PublicationControl::default())
}
pub fn export_all_with_control(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
    control: &PublicationControl,
) -> Result<Vec<PathBuf>, String> {
    if source.key().purchase_basis != PurchaseBasis::WholeProject {
        return Err("This report source is selected for a scoped purchase basis.".into());
    }
    publish_packet(dir, source.key().revision, control, |stage| {
        control.checkpoint()?;
        let calculations = source.calculations()?;
        export_with_context(
            source.project(),
            source.design(),
            &calculations.cuts,
            &calculations.estimate,
            stage,
            detailed_parts,
            source.aliases(),
            &source.scope().id,
            source.source_project(),
        )
    })
}

pub fn export_scoped_plan(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
) -> Result<Vec<PathBuf>, String> {
    export_scoped_plan_with_control(source, dir, detailed_parts, &PublicationControl::default())
}
pub fn export_scoped_plan_with_control(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
    control: &PublicationControl,
) -> Result<Vec<PathBuf>, String> {
    if source.key().purchase_basis != PurchaseBasis::IndependentScope {
        return Err("This report source is not an independent scope plan.".into());
    }
    publish_packet(dir, source.key().revision, control, |stage| {
        control.checkpoint()?;
        scoped::export_scoped_plan_into(source, stage, detailed_parts, false)
    })
}

/// Export the selected source subset as an independent buying scope, retaining whole-project labels.
pub fn export_project_scope(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
) -> Result<Vec<PathBuf>, String> {
    export_project_scope_with_control(source, dir, detailed_parts, &PublicationControl::default())
}
pub fn export_project_scope_with_control(
    source: &ReportSource,
    dir: &Path,
    detailed_parts: bool,
    control: &PublicationControl,
) -> Result<Vec<PathBuf>, String> {
    if source.key().purchase_basis != PurchaseBasis::IndependentScope {
        return Err("This report source is not an independent scope plan.".into());
    }
    publish_packet(dir, source.key().revision, control, |stage| {
        control.checkpoint()?;
        scoped::export_scoped_plan_into(source, stage, detailed_parts, true)
    })
}

pub fn export_allocation(source: &ReportSource, dir: &Path) -> Result<Vec<PathBuf>, String> {
    export_allocation_with_control(source, dir, &PublicationControl::default())
}
pub fn export_allocation_with_control(
    source: &ReportSource,
    dir: &Path,
    control: &PublicationControl,
) -> Result<Vec<PathBuf>, String> {
    if source.key().purchase_basis != PurchaseBasis::CombinedAllocation {
        return Err("This report source is not a combined-project allocation.".into());
    }
    publish_packet(dir, source.key().revision, control, |stage| {
        control.checkpoint()?;
        scoped::export_allocation_into(source, stage)
    })
}

#[cfg(test)]
#[path = "export/tests.rs"]
mod tests;

fn publish_packet(
    destination: &Path,
    revision: u64,
    control: &PublicationControl,
    render: impl FnOnce(&Path) -> Result<Vec<PathBuf>, String>,
) -> Result<Vec<PathBuf>, String> {
    control.begin()?;
    fs::create_dir_all(destination).map_err(|e| format!("Create export directory: {e}"))?;
    let id = uuid::Uuid::new_v4().simple().to_string();
    let staging = destination.join(format!(".sawdraft-staging-{id}"));
    let published = destination.join(format!("report-revision-{revision}-{id}"));
    fs::create_dir(&staging).map_err(|e| format!("Create report staging directory: {e}"))?;
    let mut staging_guard = StagingDirectory(Some(staging.clone()));
    control.checkpoint()?;
    let staged_paths = render(&staging)?;
    let relative_paths = staged_paths
        .into_iter()
        .map(|path| {
            let relative = path
                .strip_prefix(&staging)
                .map_err(|_| "Report output escaped its staging directory.".to_string())?;
            if relative.as_os_str().is_empty() || !path.is_file() {
                return Err("Report output is missing from the staging directory.".into());
            }
            Ok(relative.to_owned())
        })
        .collect::<Result<Vec<_>, String>>()?;
    control.commit(&staging, &published)?;
    staging_guard.0 = None; // Directory rename is the commit point.
    Ok(relative_paths
        .into_iter()
        .map(|relative| published.join(relative))
        .collect())
}

struct StagingDirectory(Option<PathBuf>);
impl Drop for StagingDirectory {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_dir_all(path);
        }
    }
}
#[allow(clippy::too_many_arguments)]
fn export_with_context(
    p: &Project,
    d: &Design,
    cuts: &CutPlan,
    e: &Estimate,
    dir: &Path,
    detailed_parts: bool,
    aliases: &crate::build_packet::AliasMap,
    scope_id: &str,
    context_project: &Project,
) -> Result<Vec<PathBuf>, String> {
    let current_basis = crate::project_work::source_basis(context_project);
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
    let descriptions = MaterialDescriptions::new(p, d);
    shop::csv_summaries(p, &descriptions, &workshop, dir, &mut out)?;
    write_csv(
        dir,
        "crown-requirements.csv",
        vec![
            "requirement_id",
            "owner_id",
            "cabinet_id",
            "run_id",
            "name",
            "style",
            "installed_height",
            "face_projection",
            "estimated_coverage",
            "status",
            "notes",
        ],
        d.crowns
            .iter()
            .map(|c| {
                vec![
                    c.id.clone(),
                    c.owner_id.clone(),
                    c.cabinet_id.clone(),
                    c.run_id.clone(),
                    c.name.clone(),
                    c.spec.style.label().into(),
                    c.spec.height.to_string(),
                    c.spec.projection.to_string(),
                    c.coverage.to_string(),
                    "provisional trim requirement".into(),
                    crate::crown::note(c),
                ]
            })
            .collect(),
        p,
        &mut out,
    )?;
    let part_rows = |ready_only: bool| {
        d.parts
            .iter()
            .filter(|part| !ready_only || status(part, cuts) == "ready")
            .map(|part| {
                let description = descriptions.get(part);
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
                    description.actual.clone(),
                    part.finished_width.to_string(),
                    part.finished_length.to_string(),
                    status(part, cuts).into(),
                    format!("{:?}", part.grain),
                    part.allow_rotation.to_string(),
                    part.assembly_step.to_string(),
                    description.hold_reason(&part.notes.join("; ")),
                    description.finished.clone(),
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
        "finished_thickness",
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
        "purchase-plan-reference.csv",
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
            "piece_label",
            "cabinet_label",
            "cut_disposition",
        ],
        d.parts
            .iter()
            .flat_map(|part| {
                crate::build_packet::cut_instances(part, cuts)
                    .into_iter()
                    .map(move |(i, disposition)| {
                        vec![
                            part.id.clone(),
                            i.to_string(),
                            part.cabinet_id.clone(),
                            part.name.clone(),
                            part.width.to_string(),
                            part.length.to_string(),
                            part.thickness.to_string(),
                            status(part, cuts).into(),
                            aliases.part(&part.id, i).unwrap_or("unlabeled").into(),
                            aliases.cabinet(&part.cabinet_id).unwrap_or("X00").into(),
                            disposition.label().into(),
                        ]
                    })
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "aliases.csv",
        vec!["kind", "native_id", "instance", "label"],
        aliases
            .cabinet_rows()
            .filter(|(id, _)| p.cabinet(id).is_some())
            .map(|(id, label)| vec!["cabinet".into(), id.into(), String::new(), label.into()])
            .chain(
                aliases
                    .part_rows()
                    .filter(|(id, _, _)| d.parts.iter().any(|part| part.id == *id))
                    .map(|(id, n, label)| {
                        vec!["part".into(), id.into(), n.to_string(), label.into()]
                    }),
            )
            .collect(),
        p,
        &mut out,
    )?;
    let procurement = crate::project_work::procurement(p, d, cuts, e, scope_id);
    write_csv(
        dir,
        "procurement-summary.csv",
        vec![
            "name",
            "unit",
            "required",
            "confirmed_available",
            "pending",
            "physical_shortage",
            "still_to_order",
            "surplus",
            "packages_to_purchase",
            "purchase_coverage",
            "unfulfilled_order",
            "buying_instruction",
            "remaining_cost_cents",
            "confirmed",
        ],
        procurement
            .rows
            .iter()
            .map(|r| {
                vec![
                    r.name.clone(),
                    crate::project_work::supply_unit(&r.basis).into(),
                    r.required.to_string(),
                    r.confirmed_available.to_string(),
                    r.pending.to_string(),
                    r.physical_shortage.to_string(),
                    r.to_order.to_string(),
                    r.surplus.to_string(),
                    r.purchase_quantity.to_string(),
                    r.purchase_coverage.to_string(),
                    r.unfulfilled_order.to_string(),
                    crate::project_work::purchase_instruction(r),
                    optional(r.net_cost_cents),
                    r.recorded.to_string(),
                ]
            })
            .collect(),
        p,
        &mut out,
    )?;
    write_csv(
        dir,
        "purchase-offers.csv",
        vec![
            "requirement",
            "stock_id",
            "offer",
            "packages",
            "package_size",
            "physical_coverage",
            "price_unit",
            "billed_quantity",
            "unit_price_cents",
            "estimated_cost_cents",
        ],
        procurement
            .rows
            .iter()
            .flat_map(|row| {
                row.offers.iter().map(move |offer| {
                    vec![
                        row.name.clone(),
                        offer.stock_id.clone(),
                        offer.name.clone(),
                        offer.purchase_quantity.to_string(),
                        offer.package_size.to_string(),
                        offer.physical_coverage.to_string(),
                        format!("{:?}", offer.price_unit),
                        offer.billed_quantity.to_string(),
                        optional(offer.unit_price_cents),
                        optional(offer.cost_cents),
                    ]
                })
            })
            .collect(),
        p,
        &mut out,
    )?;
    let purchase_path = dir.join("purchases.csv");
    let purchase_data = fs::read(dir.join("procurement-summary.csv")).map_err(|e| e.to_string())?;
    write_file(&purchase_path, purchase_data)?;
    out.push(purchase_path);
    let pages = if detailed_parts {
        let mut pages = vec![];
        let mut intro=vec![format!("{} cabinets | source basis {} | revision {}",p.rooms.iter().flat_map(|r|&r.runs).map(|r|r.cabinets.len()).sum::<usize>(),current_basis,p.revision),"Design / Buy / Cut / Build. This packet is a design and status snapshot; exporting does not record an order, receipt, cut or assembly.".into()];
        match &p.workshop_handoff {
            Some(h) => intro.push(format!(
                "Workshop basis recorded at revision {}: {}. {} unresolved checks at handoff.",
                h.recorded_revision,
                if h.source_basis == current_basis {
                    "source current"
                } else {
                    "SOURCE CHANGED - inspect changed instructions and started work"
                },
                h.unresolved_checks.len()
            )),
            None => intro.push("Workshop basis NOT RECORDED - current design preview.".into()),
        }
        intro.extend(p.rooms.iter().flat_map(|room| {
            room.runs.iter().flat_map(move |run| {
                run.cabinets.iter().map(move |c| {
                    format!(
                        "{} {} | {} / {} | W {} x H {} x D {}",
                        aliases.cabinet(&c.id).unwrap_or("X00"),
                        c.name,
                        room.name,
                        run.name,
                        c.width.display(),
                        c.height.display(),
                        c.depth.display()
                    )
                })
            })
        }));
        table_pages(
            p,
            "Design - cabinet schedule and instruction basis",
            intro,
            &mut pages,
        );
        for room in &p.rooms {
            for run in &room.runs {
                for face in 0..=if run.kind == RunKind::Island { 1 } else { 0 } {
                    scene_page(
                        p,
                        &format!("Design - {} / {} / face {}", room.name, run.name, face + 1),
                        &drawing::elevation_scene(p, d, &run.id, face, None, true),
                        &mut pages,
                    );
                    if let Some(chain) = crate::clearance::width_chain(
                        context_project,
                        &run.id,
                        face,
                        crate::measure::Length::ZERO,
                        run.effective_ceiling(room.ceiling),
                    ) {
                        let mut lines=vec![format!("Full installation context: measured {} | union occupied {} | unallocated {}",chain.measured.display(),chain.occupied.display(),chain.remaining.display()),"Fitting allowance is a TOTAL RIGHT-END reserve. Shared filler/operating space is counted once. Raw stile scribe/milling stock is extra cut stock; preserve recorded installed reservations.".into()];
                        lines.extend(chain.terms.iter().map(|t| {
                            format!(
                                "{} | {} to {} | {}",
                                t.name,
                                t.start.display(),
                                t.end.display(),
                                (t.end - t.start).display()
                            )
                        }));
                        lines.extend(chain.conflicts);
                        table_pages(
                            p,
                            &format!(
                                "Design - width reconciliation / {} / face {}",
                                run.name,
                                face + 1
                            ),
                            lines,
                            &mut pages,
                        );
                    }
                }
            }
        }
        let mut buy=vec![format!("Estimated REMAINING purchase cost: {} {}. Requirements and confirmations belong to this named scope.",p.currency,procurement.total_cost_cents.map(|c|format!("{:.2}",c as f64/100.)).unwrap_or_else(||format!("{:.2} known; INCOMPLETE",procurement.known_cost_cents as f64/100.))),"Required is gross demand. Available is checked existing supply plus receipts. Pending is ordered but not received. Still to order deducts both. Catalog stock alone is not confirmed on hand.".into()];
        buy.splice(
            0..0,
            shop::table_lines(&format!("Buying scope: {}", p.name), 720., 9.),
        );
        for note in crate::construction::consumable_notes(p) {
            buy.push(format!(
                "WORKSHOP SUPPLY (quantity/cost not included): {note}"
            ));
        }
        for (name, count) in crate::construction::pending_fasteners(p, d) {
            buy.push(format!("SPECIFY BEFORE BUYING: {count} {name}. Prototype allowance from selected handle fixings; confirm thread, length and hole spacing. Excluded from purchase-ready quantities/cost."));
        }
        buy.push(format!("TOTAL TO BUY{}: {:.0} sheets | {:.2} hardwood board ft | {:.0} measured boards (whole packages included; see separate material/thickness rows)",if material_description::partial_quantities(d, cuts) { " (known quantities; INCOMPLETE)" } else { "" },procurement.rows.iter().filter(|r|matches!(r.basis,SupplyBasis::Sheet{..})).map(|r|r.purchase_coverage).fold(0.,|total,value|total+value),procurement.rows.iter().map(|r|r.purchase_board_feet).fold(0.,|total,value|total+value),procurement.rows.iter().filter(|r|matches!(r.basis,SupplyBasis::Board{..})).map(|r|r.purchase_coverage).fold(0.,|total,value|total+value)));
        for r in &procurement.rows {
            let instruction = crate::project_work::purchase_instruction(r);
            if let SupplyBasis::Hardware { hardware_id, .. } = &r.basis {
                buy.push(format!("{instruction} - {}", r.name));
                if p.hardware_item(hardware_id)
                    .is_some_and(|h| h.kind == HardwareKind::GlassInsert)
                {
                    buy.push("  Glass door inserts: supplier to confirm final size, thickness and retention. Not a glass cut-size schedule.".into());
                }
            } else {
                buy.push(instruction);
            }
            match &r.basis {
                SupplyBasis::BulkBoardFeet {
                    rough_thickness, ..
                } => buy.push(format!(
                    "  Rough thickness {} | price per board ft {} {}",
                    rough_thickness.display(),
                    p.currency,
                    r.unit_price_cents
                        .map(|c| format!("{:.2}", c as f64 / 100.))
                        .unwrap_or_else(|| "UNKNOWN".into())
                )),
                SupplyBasis::Sheet {
                    thickness,
                    width,
                    length,
                    ..
                } => buy.push(format!(
                    "  {} thick | {} x {} sheet",
                    thickness.display(),
                    width.display(),
                    length.display()
                )),
                SupplyBasis::Board {
                    rough_thickness,
                    width,
                    length,
                    ..
                } => buy.push(format!(
                    "  {} rough | {} x {} board | {:.2} board ft to buy",
                    rough_thickness.display(),
                    width.display(),
                    length.display(),
                    r.purchase_board_feet
                )),
                SupplyBasis::Hardware { .. } => {}
            }

            buy.push(format!(
                "{} | {} | required {:.2} | available {:.2} | pending {:.2} | STILL TO ORDER {:.2}",
                r.name,
                crate::project_work::supply_unit(&r.basis),
                r.required,
                r.confirmed_available,
                r.pending,
                r.to_order
            ));
            buy.push(format!("  Not yet available {:.2} | surplus incl. orders {:.2} | estimated remaining {} {} | {}",r.physical_shortage,r.surplus,p.currency,r.net_cost_cents.map(|c|format!("{:.2}",c as f64/100.)).unwrap_or_else(||"unknown".into()),if r.recorded{"confirmation recorded"}else{"supply UNCONFIRMED"}));
            if r.minimum_blank_length > crate::measure::Length::ZERO {
                buy.push(format!("  Usable blanks up to {} wide x {} long. Board-foot coverage is estimated; not an exact board layout.",r.minimum_blank_width.display(),r.minimum_blank_length.display()));
            }
        }
        for record in p.material_records.iter().filter(|r| r.scope_id == scope_id) {
            buy.push(format!(
                "Confirmation at revision {}: {}",
                record.recorded_revision, record.source
            ));
        }
        buy.extend(procurement.issues.iter().cloned());
        table_pages(
            p,
            "Buy - requirements, available supply and remaining orders",
            buy,
            &mut pages,
        );
        shop::blank_pages_with_aliases(p, &workshop, aliases, &mut pages);
        shop::map_pages(p, cuts, aliases, &mut pages);
        shop::build_pages(p, d, aliases, &mut pages);
        if detailed_parts {
            shop::hardwood_reference(p, &workshop, &mut pages);
            for part in &d.parts {
                scene_page(
                    p,
                    &format!(
                        "Technical - {} / {}",
                        aliases.part(&part.id, 1).unwrap_or("unlabeled"),
                        part.name
                    ),
                    &drawing::part_scene(p, d, &part.id, true),
                    &mut pages,
                );
            }
            table_pages(
                p,
                "Technical - full checks",
                d.issues
                    .iter()
                    .map(|i| {
                        format!(
                            "{:?} {} / {}: {}",
                            i.severity, i.entity_id, i.field, i.message
                        )
                    })
                    .collect(),
                &mut pages,
            );
        }
        pages
    } else {
        visual::pages(p, d, cuts, e, aliases, context_project, scope_id)
    };
    let path = dir.join(format!("workshop-revision-{}.pdf", p.revision));
    write_file(&path, pdf(&pages))?;
    out.push(path);
    let mut shown = p.clone();
    shown.name = context_project.name.clone();
    let mut maps = vec![];
    shop::map_pages(&shown, cuts, aliases, &mut maps);
    if maps.is_empty() {
        table_pages(&shown, "Cut maps", vec!["No stock maps. Bulk hardwood uses the size schedule; held pieces must be resolved before cutting.".into()], &mut maps);
    }
    let mut machining = vec![];
    shop::build_pages(&shown, d, aliases, &mut machining);
    let supplies = crate::construction::consumable_notes(p);
    if !supplies.is_empty() {
        table_pages(
            &shown,
            "Workshop supplies - quantities not included",
            supplies.into_iter().map(str::to_owned).collect(),
            &mut machining,
        );
    }
    for (name, pages) in [
        ("cut-maps", maps),
        (
            "part-labels",
            visual::label_pages(context_project, d, cuts, aliases),
        ),
        ("machining-reference", machining),
    ] {
        let path = dir.join(format!("{name}-revision-{}.pdf", p.revision));
        write_file(&path, pdf(&pages))?;
        out.push(path);
    }
    Ok(out)
}
