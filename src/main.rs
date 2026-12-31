use sawdraft::{
    application::{Session, calculate_safely},
    cutting, defaults, estimate, export, persistence,
};
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("SawDraft: {error}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| -> Option<&str> {
        args.iter()
            .position(|x| x == flag)
            .and_then(|i| args.get(i + 1))
            .map(String::as_str)
    };
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "SawDraft\n  sawdraft [HOUSE.cabinet] [--demo] [--project HOUSE.cabinet]\n  sawdraft --generate-demo HOUSE.cabinet\n  sawdraft --validate HOUSE.cabinet\n  sawdraft --export HOUSE.cabinet OUTPUT_FOLDER\n  sawdraft --export-cabinet HOUSE.cabinet CABINET_ID OUTPUT.cabinet\n  sawdraft --schema [cabinet]\n  sawdraft --demo --snapshot PREVIEW.png [--view front|back|left|right|top|bottom|section|part|plan|elevation|cutting|costs]\n\nNo account or network service is required. Missing sink specifications and prices remain explicit, not assumed."
        );
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--schema") {
        println!(
            "{}",
            if args.get(i + 1).is_some_and(|x| x == "cabinet") {
                include_str!("../schema/cabinet.schema.json")
            } else {
                include_str!("../schema/project.schema.json")
            }
        );
        return Ok(());
    }
    if let Some(path) = value("--generate-demo") {
        sawdraft::application::Session::new(defaults::demo_project())
            .save_as(&PathBuf::from(path))?;
        println!(
            "Saved sample house: {path}. Dimensions and prices are examples; sink installation is provisional."
        );
        return Ok(());
    }
    if let Some(path) = value("--validate") {
        let p = persistence::load_project(&PathBuf::from(path))?;
        let d = calculate_safely(&p);
        let cuts = cutting::optimize(&p, &d);
        let costs = estimate::estimate(&p, &d, &cuts);
        println!("{}",serde_json::to_string_pretty(&serde_json::json!({"project":p.name,"revision":p.revision,"parts":d.parts.len(),"ready_parts":d.parts.iter().filter(|p|p.ready).count(),"ready_to_cut":!d.parts.is_empty()&&d.parts.iter().all(|p|p.ready)&&cuts.exclusions.is_empty()&&!d.issues.iter().any(|i|i.severity==sawdraft::model::Severity::Error),"issues":d.issues,"cutting_issues":cuts.issues,"excluded_parts":cuts.exclusions,"purchase":costs})).map_err(|e|e.to_string())?);
        if d.issues
            .iter()
            .any(|i| i.severity == sawdraft::model::Severity::Error)
        {
            return Err("Design contains errors; see the report above".into());
        }
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--export") {
        let path = args
            .get(i + 1)
            .ok_or("--export needs an input project and output folder")?;
        let folder = args.get(i + 2).ok_or("--export needs an output folder")?;
        let p = persistence::load_project(&PathBuf::from(path))?;
        let session = Session::new(p);
        let source = session.report_source();
        for output in export::export_all(&source, &PathBuf::from(folder))? {
            println!("{}", output.display());
        }
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--export-cabinet") {
        let path = args
            .get(i + 1)
            .ok_or("Provide project, cabinet id, output file")?;
        let id = args.get(i + 2).ok_or("Provide cabinet id")?;
        let out = args.get(i + 3).ok_or("Provide output file")?;
        let p = persistence::load_project(&PathBuf::from(path))?;
        persistence::export_cabinet(&p, id, &PathBuf::from(out))?;
        println!("Saved reusable cabinet: {out}");
        return Ok(());
    }
    let path = startup_project_path(&args);
    // Only explicit demo/capture modes preload a standalone editor. Ordinary
    // launch files belong to DesktopApp's owned-open and error presentation.
    let demo = args.iter().any(|a| a == "--demo");
    let capture = args.iter().any(|a| a == "--snapshot");
    let project = if demo || capture {
        Some(if let Some(path) = &path {
            persistence::load_project(path)?
        } else if demo {
            defaults::demo_project()
        } else {
            defaults::empty_project()
        })
    } else {
        None
    };
    #[cfg(feature = "gui")]
    {
        use sawdraft::ui::DesignerApp;
        let snapshot = value("--snapshot").map(PathBuf::from);
        let view = value("--view").unwrap_or("front").to_string();
        let options = eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_inner_size([1600., 1000.])
                .with_min_inner_size([1000., 700.]),
            renderer: eframe::Renderer::Glow,
            ..Default::default()
        };
        eframe::run_native(
            "SawDraft",
            options,
            Box::new(move |_cc| {
                let Some(project) = project else {
                    return Ok(Box::new(sawdraft::ui::DesktopApp::with_startup_path(path))
                        as Box<dyn eframe::App>);
                };
                // Captures render the loaded saved snapshot without opening an
                // editing session on its source (ownership, recovery or recents).
                let editor_path = if snapshot.is_some() { None } else { path };
                let mut app = DesignerApp::new(project, editor_path);
                if snapshot.is_none() {
                    app.enable_recent_projects(
                        sawdraft::persistence::unsaved_project_path()
                            .with_file_name("recent-projects.json"),
                    );
                }
                if snapshot.is_some() {
                    app.set_view_for_capture(&view);
                }
                Ok(if let Some(path) = snapshot {
                    Box::new(SnapshotApp {
                        inner: app,
                        path,
                        frames: 0,
                        requested: false,
                    }) as Box<dyn eframe::App>
                } else {
                    Box::new(app) as Box<dyn eframe::App>
                })
            }),
        )
        .map_err(|e| format!("Open native window: {e}"))?;
        Ok(())
    }
    #[cfg(not(feature = "gui"))]
    {
        let _ = (project, path);
        Err("This build has no GUI. Use --help for headless commands, or build with the default gui feature.".into())
    }
}
#[cfg(feature = "gui")]
struct SnapshotApp {
    inner: sawdraft::ui::DesignerApp,
    path: PathBuf,
    frames: u32,
    requested: bool,
}
#[cfg(feature = "gui")]
impl eframe::App for SnapshotApp {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        self.inner.show(ctx);
        self.frames += 1;
        if self.frames > 5 && !self.requested {
            ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Screenshot(Default::default()));
            self.requested = true;
        }
        let capture = ctx.input(|i| {
            i.events.iter().find_map(|e| {
                if let eframe::egui::Event::Screenshot { image, .. } = e {
                    Some(image.clone())
                } else {
                    None
                }
            })
        });
        if let Some(image) = capture {
            let bytes: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
            let result = (|| -> Result<(), String> {
                let pixels =
                    image::RgbaImage::from_raw(image.size[0] as u32, image.size[1] as u32, bytes)
                        .ok_or("Invalid screenshot dimensions")?;
                let mut encoded = std::io::Cursor::new(Vec::new());
                let format =
                    image::ImageFormat::from_path(&self.path).map_err(|e| e.to_string())?;
                image::DynamicImage::ImageRgba8(pixels)
                    .write_to(&mut encoded, format)
                    .map_err(|e| e.to_string())?;
                persistence::write_output(&self.path, encoded.get_ref())
            })();
            match result {
                Ok(()) => println!("Native GUI screenshot: {}", self.path.display()),
                Err(e) => eprintln!("Screenshot: {e}"),
            }
            ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
        }
        if self.frames > 300 {
            eprintln!("Timed out waiting for native screenshot");
            ctx.send_viewport_cmd(eframe::egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

fn startup_project_path(args: &[String]) -> Option<PathBuf> {
    args.iter()
        .position(|a| a == "--project")
        .and_then(|i| args.get(i + 1))
        .or_else(|| args.first().filter(|a| !a.starts_with('-')))
        .map(PathBuf::from)
}

#[cfg(test)]
mod startup_tests {
    use super::*;
    #[test]
    fn desktop_paths_and_explicit_projects_keep_spaces_and_legacy_extensions() {
        for filename in ["/tmp/My house.cabinet", "/tmp/Old house.cabinet.json"] {
            assert_eq!(
                startup_project_path(&[filename.into()]),
                Some(PathBuf::from(filename))
            );
            assert_eq!(
                startup_project_path(&["--project".into(), filename.into()]),
                Some(PathBuf::from(filename))
            );
        }
        assert_eq!(
            startup_project_path(&["--snapshot".into(), "preview.png".into()]),
            None
        );
        assert_eq!(startup_project_path(&[]), None);
    }
}
