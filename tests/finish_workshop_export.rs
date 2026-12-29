//! #92 acceptance seam: accepted Session -> captured ReportSource -> real packet.
//! Poppler checks the exported text; vector checks compare physical corner shapes,
//! independent of PDF colors, fonts, pagination, and renderer helper names.
//! See finish_workshop_export_visual_review.md for required human visual evidence.
use sawdraft::{
    application::{ReportSource, Session},
    build_packet::{self, BuildPacket},
    defaults,
    drawing::{Scene, Shape, View},
    export,
    measure::Length,
    model::*,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::Command,
};

fn n(s: &str) -> Length {
    s.parse().unwrap()
}

fn accepted() -> Session {
    let mut p = defaults::legacy_project();
    p.rooms[0].width = n("240");
    p.rooms[0].obstacles.clear();
    p.profiles[0].case_inset_left = Length::ZERO;
    p.profiles[0].case_inset_right = Length::ZERO;
    for (id, thickness, name) in [
        (
            "finish-quarter",
            "1/4",
            "Walnut veneer quarter finish plywood with a deliberately long supplier description",
        ),
        (
            "finish-measured",
            "3/16",
            "Measured walnut veneer nominal quarter plywood from a different supplier",
        ),
    ] {
        let mut m = p.material("ply14").unwrap().clone();
        m.id = id.into();
        m.name = name.into();
        m.nominal = "1/4".into();
        m.thickness = n(thickness);
        m.rough_thickness = n(thickness);
        m.purchase_allowance_percent = 0.;
        p.materials.push(m);
        let mut stock = p
            .stocks
            .iter()
            .find(|s| s.material_id == "ply14")
            .unwrap()
            .clone();
        stock.id = format!("offer-{id}");
        stock.material_id = id.into();
        stock.available = None;
        stock.existing = false;
        stock.price_cents = Some(5000);
        p.stocks.push(stock);
    }
    let mut run = Run::new(
        "Mixed finish construction and independent kick bases",
        RunKind::Wall,
    );
    run.id = "wall".into();
    run.length = n("180");
    run.fitting_allowance = Length::ZERO;
    run.platform.enabled = true;
    run.platform.height = n("4");
    run.platform.setback = n("4");
    for (id, kind, offset) in [
        ("a", CabinetKind::Upper, "12"),
        ("b", CabinetKind::Base, "60"),
        ("c", CabinetKind::Base, "102"),
    ] {
        let mut c = Cabinet::preset(
            kind,
            &format!("{id} long named walnut cabinet for workshop construction"),
        );
        c.id = id.into();
        c.offset = n(offset);
        c.width = n("30");
        c.height = if kind == CabinetKind::Upper {
            n("30")
        } else {
            n("34")
        };
        // Actual face frame is 3/4: side skin ends at the frame-back plane Y=24.
        c.depth = n("24 3/4");
        c.mount_height = if kind == CabinetKind::Upper {
            n("54")
        } else {
            Length::ZERO
        };
        c.mounting_fasteners = Some(4);
        c.surfaces.left = Surface::Unfinished;
        c.surfaces.right = Surface::Unfinished;
        c.sections[0].fronts = vec![Front::new(FrontKind::Open)];
        run.cabinets.push(c);
    }
    p.rooms[0].runs = vec![run];
    p.finish_panels = Some(FinishPanelSettings {
        enabled: false,
        material: PlywoodChoice::MaterialId("finish-quarter".into()),
        trim_allowance: n("1/8"),
    });
    let mut s = Session::new(p);
    let mut next = s.project().clone();
    next.finish_panels.as_mut().unwrap().enabled = true;
    for id in ["a", "b", "c"] {
        let kick = if id == "a" {
            FinishFaceMode::LeaveUncovered
        } else {
            FinishFaceMode::Cover
        };
        next.cabinet_mut(id).unwrap().finish_panels = Some(CabinetFinishPanels {
            material: (id == "c").then(|| PlywoodChoice::MaterialId("finish-measured".into())),
            faces: FinishPanelFaces {
                left: FinishFaceMode::Cover,
                right: FinishFaceMode::Cover,
                back: FinishFaceMode::Cover,
            },
            base_faces: FinishBaseFaces {
                front: kick,
                left: kick,
                right: kick,
                back: kick,
            },
            ..Default::default()
        });
    }
    let preview = s.preview_project(next);
    assert!(
        preview.blocking_errors().is_empty(),
        "{:?}",
        preview.blocking_errors()
    );
    s.apply(preview).unwrap();
    s.mark_progress("a/finish-left", BuildState::Cut).unwrap();
    s
}

struct Packet {
    root: PathBuf,
    files: Vec<PathBuf>,
}
impl Packet {
    fn new(source: &ReportSource) -> Self {
        let root = std::env::temp_dir().join(format!("finish-workshop-{}", uuid::Uuid::new_v4()));
        // The ordinary pictured workshop packet, not the technical alternate layout.
        let files = export::export_all(source, &root).unwrap();
        Self { root, files }
    }
    fn file(&self, name: &str) -> &Path {
        self.files
            .iter()
            .find(|p| p.file_name().unwrap() == name)
            .unwrap()
            .as_path()
    }
    fn pdf(&self, prefix: &str) -> &Path {
        self.files
            .iter()
            .find(|p| {
                p.file_name().unwrap().to_str().unwrap().starts_with(prefix)
                    && p.extension().is_some_and(|e| e == "pdf")
            })
            .unwrap()
    }
    fn text(&self, prefix: &str) -> String {
        self.text_mode(prefix, "-layout")
    }
    fn text_mode(&self, prefix: &str, mode: &str) -> String {
        let out = Command::new("pdftotext")
            .arg(mode)
            .arg(self.pdf(prefix))
            .arg("-")
            .output()
            .expect("Poppler pdftotext is required for exported-document acceptance");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn csv(&self, name: &str) -> Vec<BTreeMap<String, String>> {
        let records = csv_records(&std::fs::read_to_string(self.file(name)).unwrap());
        records[1..]
            .iter()
            .map(|row| {
                records[0]
                    .iter()
                    .cloned()
                    .zip(row.iter().cloned())
                    .collect()
            })
            .collect()
    }
}
impl Drop for Packet {
    fn drop(&mut self) {
        if std::env::var_os("SAWDRAFT_KEEP_FINISH_PACKET").is_some() {
            eprintln!("Finish packet evidence: {}", self.root.display());
        } else {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }
}

// Handles quoted commas, embedded newlines and doubled quotes in real export CSVs.
fn csv_records(s: &str) -> Vec<Vec<String>> {
    let mut rows = vec![];
    let mut row = vec![];
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            '\r' if !quoted => {}
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}
fn normalized(s: &str) -> String {
    s.replace('×', "x")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(" in", "")
}
fn expected_parts() -> Vec<(String, [&'static str; 4])> {
    let mut result = vec![];
    // Values are [raw W, raw L, final W, final L]; add 1/8 on EACH edge once.
    // Base overall height 34 includes the 4-inch kick: cabinet skins are 30 high.
    for (owner, height, raw_height, cap, raw_cap) in [
        ("a", "30", "30 1/4", "30 1/2", "30 3/4"),
        ("b", "30", "30 1/4", "30 1/2", "30 3/4"),
        ("c", "30", "30 1/4", "30 3/8", "30 5/8"),
    ] {
        for face in ["left", "right"] {
            result.push((
                format!("{owner}/finish-{face}"),
                ["24 1/4", raw_height, "24", height],
            ));
        }
        result.push((
            format!("{owner}/finish-back"),
            [raw_cap, raw_height, cap, height],
        ));
        if owner != "a" {
            // Front datum 24.75 - 4 recess = 20.75; both caps shorten returns.
            let (span, raw_span) = if owner == "b" {
                ("20 1/4", "20 1/2")
            } else {
                ("20 3/8", "20 5/8")
            };
            for face in ["front", "back", "left", "right"] {
                let (final_l, raw_l) = if matches!(face, "front" | "back") {
                    (cap, raw_cap)
                } else {
                    (span, raw_span)
                };
                result.push((
                    format!("{owner}/platform/{owner}/finish-{face}"),
                    ["4 1/4", raw_l, "4", final_l],
                ));
            }
        }
    }
    result
}

#[test]
fn finish_packet_prints_explicit_blank_trim_and_matching_physical_rows() {
    let session = accepted();
    let source = session.report_source();
    let packet = Packet::new(&source);
    let parts = packet.csv("parts-all.csv");
    let batches = packet.csv("cut-list-grouped.csv");
    let labels = packet.csv("labels.csv");
    let workshop = packet.text("workshop-");
    let paper_labels = packet.text("part-labels-");
    let maps = packet.text("cut-maps-");
    let reference = packet.text("machining-reference-");
    assert_eq!(expected_parts().len(), 17);
    assert_eq!(
        parts
            .iter()
            .filter(|r| r["part_id"].contains("/finish-"))
            .count(),
        17
    );
    for (id, sizes) in expected_parts() {
        let p = parts.iter().find(|r| r["part_id"] == id).unwrap();
        let b: Vec<_> = batches.iter().filter(|r| r["part_id"] == id).collect();
        assert_eq!(
            b.iter()
                .map(|r| r["quantity"].parse::<u32>().unwrap())
                .sum::<u32>(),
            1,
            "{id}"
        );
        let material = if id.starts_with("c/") {
            "finish-measured"
        } else {
            "finish-quarter"
        };
        let thickness = if id.starts_with("c/") { "3/16" } else { "1/4" };
        assert_eq!(p["material_id"], material);
        assert_eq!(normalized(&p["actual_thickness"]), thickness);
        assert_eq!(p["quantity"], "1");
        assert_eq!(p["grain"], "AlongLength");
        assert_eq!(p["rotation_allowed"], "false");
        for (i, column) in [
            "raw_width",
            "raw_length",
            "finished_width",
            "finished_length",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(n(&p[*column]), n(sizes[i]), "{id} {column}");
        }
        for row in b {
            assert_eq!(row["material_id"], material);
            assert_eq!(normalized(&row["actual_thickness_in"]), thickness);
            for (i, column) in [
                "raw_width_in",
                "raw_length_in",
                "finished_width_in",
                "finished_length_in",
            ]
            .iter()
            .enumerate()
            {
                assert_eq!(n(&row[*column]), n(sizes[i]), "batch {id} {column}");
            }
            assert_eq!(row["grain_and_rotation"], "Grain along length; no rotation");
        }
        let alias = source.aliases().part(&id, 1).unwrap();
        let label = labels.iter().find(|r| r["part_id"] == id).unwrap();
        assert_eq!(label["piece_label"], alias);
        assert_eq!(n(&label["raw_width"]), n(sizes[0]));
        assert_eq!(n(&label["raw_length"]), n(sizes[1]));
        let raw_pair = format!("{} x {}", sizes[0], sizes[1]);
        let final_pair = format!("{} x {}", sizes[2], sizes[3]);
        assert!(
            paper_labels.split('\u{c}').any(|page| page.contains(alias)
                && normalized(page).contains(&format!("Raw: {raw_pair}"))),
            "paper label lost raw size for {alias}"
        );
        assert!(
            reference.split('\u{c}').any(|page| page.contains(alias)
                && normalized(page).contains(&format!("{raw_pair} raw"))
                && normalized(page).contains(&format!("{final_pair} finished"))),
            "batch/build reference lost raw or final size for {alias}"
        );
        for (name, text) in [
            ("labels", &paper_labels),
            ("maps", &maps),
            ("batch summary", &reference),
        ] {
            assert!(text.contains(alias), "missing {alias} in {name}");
        }
    }
    assert_finish_text_inside_pages(&packet, &source);
    let material_text = packet.text_mode("workshop-", "-raw");
    for material in ["finish-quarter", "finish-measured"] {
        let name = &source.project().material(material).unwrap().name;
        assert!(
            normalized(&material_text).contains(&normalized(name)),
            "material legend lost full supplier name"
        );
    }
    // Each physical face must be associated with both captions on a build page;
    // generic glossary text or captions on another cabinet's page do not satisfy it.
    for (id, sizes) in expected_parts() {
        let alias = source.aliases().part(&id, 1).unwrap();
        let blank = format!("Cut blank {} x {}", sizes[0], sizes[1]);
        let trim = format!("Trim to {} x {}", sizes[2], sizes[3]);
        assert!(
            workshop.split('\u{c}').any(|page| page.contains(alias)
                && normalized(page).contains(&blank)
                && normalized(page).contains(&trim)),
            "finish build page must pair {alias} with explicit {blank} and {trim}"
        );
    }
}

// Poppler's actual rendered text extents catch long-name/caption clipping.
// Visual review remains necessary for collisions between text and drawing strokes.
fn assert_finish_text_inside_pages(packet: &Packet, source: &ReportSource) {
    let out = Command::new("pdftotext")
        .arg("-bbox")
        .arg(packet.pdf("workshop-"))
        .arg("-")
        .output()
        .unwrap();
    assert!(out.status.success());
    let xml = String::from_utf8(out.stdout).unwrap();
    let attr = |tag: &str, name: &str| -> f64 {
        tag.split_once(&format!("{name}=\""))
            .unwrap()
            .1
            .split('"')
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    for page in xml.split("<page ").skip(1) {
        let page = page.split("</page>").next().unwrap();
        if !expected_parts()
            .iter()
            .any(|(id, _)| page.contains(source.aliases().part(id, 1).unwrap()))
        {
            continue;
        }
        let header = page.split('>').next().unwrap();
        let width = attr(header, "width");
        let height = attr(header, "height");
        for word in page.split("<word ").skip(1) {
            let word = word.split("</word>").next().unwrap();
            assert!(
                attr(word, "xMin") >= 0.
                    && attr(word, "yMin") >= 0.
                    && attr(word, "xMax") <= width
                    && attr(word, "yMax") <= height,
                "finish workshop text must stay inside the printed page: {word}"
            );
        }
    }
}

// PDF is intentionally uncompressed in this repository. Read page streams, not
// production source: this allows arbitrary adapter typography around the scene.
fn vector_pages(packet: &Packet) -> Vec<String> {
    std::fs::read_to_string(packet.pdf("workshop-"))
        .unwrap()
        .split("\nstream\n")
        .skip(1)
        .filter_map(|s| s.split_once("endstream").map(|(p, _)| p.to_owned()))
        .collect()
}
fn rectangles(page: &str) -> Vec<[f64; 4]> {
    page.lines()
        .filter_map(|line| {
            let words: Vec<_> = line.split_whitespace().collect();
            let pos = words.iter().position(|w| *w == "re")?;
            if pos < 4 || !matches!(words.get(pos + 1), Some(&"B" | &"S" | &"f")) {
                return None;
            }
            Some([
                words[pos - 4].parse().ok()?,
                words[pos - 3].parse().ok()?,
                words[pos - 2].parse().ok()?,
                words[pos - 1].parse().ok()?,
            ])
        })
        .collect()
}
fn contains_layout(rects: &[[f64; 4]], expected: &[[f64; 4]]) -> bool {
    // Infer scale from the widest member, not a rounded sub-point skin edge.
    let reference = expected
        .iter()
        .max_by(|a, b| a[2].total_cmp(&b[2]))
        .unwrap();
    rects.iter().any(|anchor| {
        let scale = anchor[2] / reference[2];
        if scale <= 0. || (anchor[3] - reference[3] * scale).abs() > 0.06 {
            return false;
        }
        let dx = anchor[0] - reference[0] * scale;
        let dy = anchor[1] - reference[1] * scale;
        expected.iter().all(|r| {
            rects.iter().any(|s| {
                (s[0] - dx - r[0] * scale).abs() < 0.06
                    && (s[1] - dy - r[1] * scale).abs() < 0.06
                    && (s[2] - r[2] * scale).abs() < 0.06
                    && (s[3] - r[3] * scale).abs() < 0.06
            })
        })
    })
}
fn scene_rectangles(scene: &Scene) -> Vec<[f64; 4]> {
    scene
        .shapes
        .iter()
        .filter_map(|s| match s {
            Shape::Rect { x, y, w, h, .. } => Some([*x, -y - h, *w, *h]),
            _ => None,
        })
        .collect()
}

#[test]
fn workshop_cabinet_corner_views_match_fitted_shared_scene_at_actual_thickness() {
    let session = accepted();
    let source = session.report_source();
    let packet = Packet::new(&source);
    let build = BuildPacket::new(source.project(), source.design(), source.aliases());
    let pages = vector_pages(&packet);
    for (owner, t) in [("a", 0.25), ("c", 0.1875)] {
        let sheet = build
            .cabinet_sheets
            .iter()
            .find(|s| s.cabinet.id == owner)
            .unwrap();
        let chunk = sheet.chunks.iter().find(|c| c.title == "Carcass").unwrap();
        let ids = [
            format!("{owner}/finish-left"),
            format!("{owner}/finish-right"),
            format!("{owner}/finish-back"),
        ];
        let focus: Vec<_> = ids.iter().map(String::as_str).collect();
        let shared = build_packet::assembly_preview_scene(chunk, View::Top, &focus);
        // Both side rear edges meet a full-width cap; no raw allowance, gap,
        // explosion or frame-front envelope substituted for rear geometry.
        let expected = [
            [-t, 0., t, 24.],
            [30., 0., t, 24.],
            [-t, -t, 30. + 2. * t, t],
        ];
        assert!(
            contains_layout(&scene_rectangles(&shared), &expected),
            "fixture shared scene must match independently drawn cabinet corner"
        );
        let aliases: Vec<_> = ids
            .iter()
            .map(|id| source.aliases().part(id, 1).unwrap())
            .collect();
        assert!(
            pages
                .iter()
                .any(|page| contains_layout(&rectangles(page), &expected)
                    && aliases.iter().all(|a| page.contains(a))),
            "workshop must show the shared fitted cabinet side/back cap corner with all face labels: {owner}"
        );
    }
}

#[test]
fn workshop_kick_corner_views_show_both_caps_and_keep_independent_base_labels() {
    let session = accepted();
    let source = session.report_source();
    let packet = Packet::new(&source);
    let build = BuildPacket::new(source.project(), source.design(), source.aliases());
    let pages = vector_pages(&packet);
    for (owner, t) in [("b", 0.25), ("c", 0.1875)] {
        let sheet = build
            .cabinet_sheets
            .iter()
            .find(|s| s.cabinet.id == owner)
            .unwrap();
        let kick = sheet
            .chunks
            .iter()
            .find(|c| c.title == "Kick plate")
            .unwrap();
        let panels: Vec<_> = kick
            .parts
            .iter()
            .filter(|p| p.part.role == "kick-finish-panel")
            .collect();
        assert_eq!(panels.len(), 4);
        assert!(
            panels
                .iter()
                .all(|p| p.part.cabinet_id == owner && p.part.shared_with.is_empty())
        );
        let ids: Vec<_> = panels.iter().map(|p| p.part.id.as_str()).collect();
        let shared = build_packet::assembly_preview_scene(kick, View::Top, &ids);
        // 24.75 cabinet front - 4 finished recess = 20.75 front outer plane.
        // Rear cap occupies [0,t], front [20.75-t,20.75]; side returns touch both.
        let expected = [
            [-t, t, t, 20.75 - 2. * t],
            [30., t, t, 20.75 - 2. * t],
            [-t, 0., 30. + 2. * t, t],
            [-t, 20.75 - t, 30. + 2. * t, t],
        ];
        assert!(
            contains_layout(&scene_rectangles(&shared), &expected),
            "fixture shared scene must match independently drawn kick corners"
        );
        let aliases: Vec<_> = ids
            .iter()
            .map(|id| source.aliases().part(id, 1).unwrap())
            .collect();
        assert!(
            pages
                .iter()
                .any(|page| contains_layout(&rectangles(page), &expected)
                    && aliases.iter().all(|a| page.contains(a))),
            "workshop must show both fitted kick caps meeting returns with four independent owner labels: {owner}"
        );
    }
}

fn semantic_files(packet: &Packet) -> BTreeMap<String, String> {
    packet
        .files
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "csv"))
        .map(|p| {
            (
                p.file_name().unwrap().to_str().unwrap().into(),
                std::fs::read_to_string(p).unwrap(),
            )
        })
        .collect()
}
#[test]
fn captured_and_reopened_finish_packets_preserve_sizes_labels_progress_and_buying() {
    let mut session = accepted();
    let save = std::env::temp_dir().join(format!("finish-reopen-{}.json", uuid::Uuid::new_v4()));
    session.save_as(&save).unwrap();
    let source = session.report_source();
    let before = source.project().clone();
    let design = serde_json::to_value(source.design()).unwrap();
    assert_eq!(before.progress["a/finish-left"].state, BuildState::Cut);
    let cuts = serde_json::to_value(&source.calculations().unwrap().cuts).unwrap();
    let buying = serde_json::to_value(&source.calculations().unwrap().estimate).unwrap();
    let first = Packet::new(&source);
    // Change the live owner after capture; old export must not read its new state.
    let mut next = session.project().clone();
    next.cabinet_mut("a").unwrap().name = "LIVE OWNER CHANGED AFTER CAPTURE".into();
    session.apply(session.preview_project(next)).unwrap();
    let live = session.project().clone();
    let repeated = Packet::new(&source);
    assert_eq!(session.project(), &live);
    drop(session); // Release file ownership before reopening the saved project.
    let mut reopened = Session::new(defaults::legacy_project());
    reopened.open(&save).unwrap();
    let reopened_before = reopened.project().clone();
    let reopened_source = reopened.report_source();
    let reopened_packet = Packet::new(&reopened_source);
    assert_eq!(source.project(), &before);
    assert_eq!(reopened.project(), &reopened_before);
    assert_eq!(reopened.project().progress, before.progress);
    assert_eq!(serde_json::to_value(source.design()).unwrap(), design);
    assert_eq!(
        serde_json::to_value(reopened_source.design()).unwrap(),
        design
    );
    assert_eq!(
        serde_json::to_value(&source.calculations().unwrap().cuts).unwrap(),
        cuts
    );
    assert_eq!(
        serde_json::to_value(&reopened_source.calculations().unwrap().cuts).unwrap(),
        cuts
    );
    assert_eq!(
        serde_json::to_value(&source.calculations().unwrap().estimate).unwrap(),
        buying
    );
    assert_eq!(
        serde_json::to_value(&reopened_source.calculations().unwrap().estimate).unwrap(),
        buying
    );
    assert_eq!(semantic_files(&first), semantic_files(&repeated));
    assert_eq!(semantic_files(&first), semantic_files(&reopened_packet));
    let text = normalized(&first.text("workshop-"));
    assert_eq!(text, normalized(&repeated.text("workshop-")));
    assert_eq!(text, normalized(&reopened_packet.text("workshop-")));
    assert!(!text.contains("LIVE OWNER CHANGED AFTER CAPTURE"));
    std::fs::remove_file(save).unwrap();
    assert!(
        text.contains("Cut blank 24 1/4 x 30 1/4") && text.contains("Trim to 24 x 30"),
        "captured and reopened workshop packets must retain explicit finish blank and trim instructions"
    );
}
