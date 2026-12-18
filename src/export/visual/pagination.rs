//! Flow a cabinet's sections through shared pages without shrinking drawing text.
use super::*;

pub(super) struct CabinetPages<'a> {
    p: &'a Project,
    title: String,
    location: String,
    content: String,
    pages: Vec<String>,
    y: f64,
    section: String,
    occupied: bool,
}
impl<'a> CabinetPages<'a> {
    pub fn new(p: &'a Project, title: String, location: String) -> Self {
        let mut writer = Self {
            p,
            title,
            location,
            content: String::new(),
            pages: vec![],
            y: 522.,
            section: String::new(),
            occupied: false,
        };
        writer.start();
        writer
    }
    fn start(&mut self) {
        let title = if self.pages.is_empty() {
            self.title.clone()
        } else {
            format!("{} - continued {}", self.title, self.pages.len() + 1)
        };
        self.content = page(self.p, &title);
        text_at(
            &mut self.content,
            36.,
            529.,
            10.,
            &bounded_heading(&self.location, 10., 720.),
        );
        self.y = 522.;
        self.section.clear();
        self.occupied = false;
    }
    fn end(&mut self) {
        if !self.occupied {
            return;
        }
        text_at(
            &mut self.content,
            36.,
            28.,
            8.,
            "Raw cut sizes; rail lengths include tenons. Joint details: machining-reference. See Build checks for unresolved items.",
        );
        self.pages.push(std::mem::take(&mut self.content));
    }
    pub fn place(&mut self, section: &str, height: f64, draw: impl FnOnce(&mut String, f64)) {
        let heading = if self.section == section { 0. } else { 28. };
        if self.y - heading - height < 42. && self.occupied {
            self.end();
            self.start();
        }
        if self.section != section {
            self.content.push_str(&format!(
                "0.90 0.93 0.85 rg 36 {} 720 22 re f\n",
                self.y - 22.
            ));
            bold(&mut self.content, 44., self.y - 15., 12., section);
            self.y -= 28.;
            self.section = section.to_owned();
        }
        draw(&mut self.content, self.y);
        self.y -= height;
        self.occupied = true;
    }
    pub fn finish(mut self) -> Vec<String> {
        self.end();
        self.pages
    }
}
