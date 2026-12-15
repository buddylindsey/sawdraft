//! Appliance copies use the same checked placement and change previews as cabinet copies.
use super::*;
impl Session {
    pub fn preview_duplicate_appliance(&self, id: &str) -> Result<(ChangePreview, String), String> {
        let (_, run, original) =
            crate::layout::appliance(&self.project, id).ok_or("Select an existing appliance.")?;
        if original.reserved_space {
            return Err("Select an appliance to duplicate.".into());
        }
        let mut copy = original.clone();
        copy.id = new_id("opening");
        copy.clearances_verified = false;
        for panel in &mut copy.enclosure_panels {
            panel.id = new_id("panel");
            panel.verified = false;
        }
        let names: Vec<_> = self
            .project
            .rooms
            .iter()
            .flat_map(|r| &r.runs)
            .flat_map(|r| &r.appliance_openings)
            .map(|o| o.name.as_str())
            .collect();
        let mut number = 2;
        loop {
            let name = format!("{} ({number})", original.name);
            if !names.contains(&name.as_str()) {
                copy.name = name;
                break;
            }
            number += 1;
        }
        let footprints = crate::layout::opening_footprints(&self.project, original);
        let left = footprints.iter().map(|f| f.0).min().unwrap() - original.offset;
        let right = footprints.iter().map(|f| f.1).max().unwrap() - original.offset;
        let bottom = footprints.iter().map(|f| f.2).min().unwrap();
        let top = footprints.iter().map(|f| f.3).max().unwrap();
        for gap in crate::layout::gaps(&self.project, &run.id, copy.row, bottom, top - bottom) {
            if gap.end - gap.start < right - left {
                continue;
            }
            copy.offset = gap.start - left;
            let Ok(candidate) = crate::appliances::place(&self.project, &run.id, &copy) else {
                continue;
            };
            let mut preview = self.preview_project(candidate);
            if self.validate_change(&preview).is_err() {
                continue;
            }
            preview.annotate([if original.kind.is_misc_element() {
                format!("Duplicate {} at its existing size and height above floor.", original.name)
            } else {
                format!("Duplicate {} at its existing size and height. Installation verification must be checked for the copy. Any cabinet above the original stays with the original.", original.name)
            }]);
            return Ok((preview, copy.id));
        }
        Err(format!(
            "No copy was added: {} has no fitting space at this height. Make room or lengthen this wall/island.",
            original.name
        ))
    }
}
