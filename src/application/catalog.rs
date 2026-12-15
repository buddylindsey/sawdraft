//! Conservative catalog cleanup through the same accepted-preview boundary as design edits.
use super::*;

impl Session {
    pub fn preview_remove_hardware(&self, id: &str) -> Result<ChangePreview, String> {
        let item = self
            .project
            .hardware_item(id)
            .ok_or("Hardware product no longer exists")?;
        if self.project.material_records.iter().any(
            |r| matches!(&r.basis, SupplyBasis::Hardware {hardware_id,..} if hardware_id == id),
        ) {
            return Err("Keep this product: it has recorded supply or purchase information (including earlier revisions).".into());
        }
        if self.design.hardware.iter().any(|h| h.hardware_id == id) {
            return Err(
                "Keep this product: the current design requires it, including any unverified uses."
                    .into(),
            );
        }
        let mut candidate = self.project.clone();
        candidate.hardware.retain(|h| h.id != id);
        // Validate before preparation can normalize a missing reference or recreate generated hardware.
        persistence::validate_references(&candidate).map_err(|e| format!("Keep this product: it is referenced by project settings, construction or another product. {e}"))?;
        let mut preview = self.preview_project(candidate);
        if preview.project().hardware_item(id).is_some() {
            return Err("Keep this product: project preparation still requires it.".into());
        }
        self.validate_change(&preview)?;
        preview.annotate([format!("Remove unused hardware product: {}. Recorded purchases and building work are retained. Undo can restore this catalog entry.", item.name)]);
        Ok(preview)
    }

    pub fn preview_remove_stock(&self, id: &str) -> Result<ChangePreview, String> {
        let stock = self
            .project
            .stocks
            .iter()
            .find(|s| s.id == id)
            .ok_or("Stock entry no longer exists")?;
        if stock.existing || stock.kind == StockKind::Offcut {
            return Err("Keep this entry: owned stock and offcuts are physical inventory. This action only removes unused supplier offers.".into());
        }
        if let Some(basis) = crate::project_work::stock_basis(&self.project, stock)
            && self
                .project
                .material_records
                .iter()
                .any(|r| r.basis == basis)
        {
            return Err(
                "Keep this offer: matching stock has recorded supply or purchase information."
                    .into(),
            );
        }
        let cuts = crate::cutting::optimize(&self.project, &self.design);
        if cuts
            .sheets
            .iter()
            .chain(&cuts.boards)
            .any(|m| m.stock_id == id)
        {
            return Err(
                "Keep this offer: it supplies a current sheet or board cutting map.".into(),
            );
        }
        let estimate = crate::estimate::estimate(&self.project, &self.design, &cuts);
        let buying = crate::project_work::procurement(
            &self.project,
            &self.design,
            &cuts,
            &estimate,
            &self.project.id,
        );
        if buying
            .rows
            .iter()
            .any(|r| r.offers.iter().any(|o| o.stock_id == id))
        {
            return Err("Keep this offer: it is selected in the current purchase list.".into());
        }
        let mut candidate = self.project.clone();
        candidate.stocks.retain(|s| s.id != id);
        persistence::validate_references(&candidate)?;
        let mut preview = self.preview_project(candidate);
        self.validate_change(&preview)?;
        preview.annotate([format!("Remove unused supplier offer: {}. Recorded purchases, owned stock and building work are retained. Undo can restore this catalog entry.", stock.name)]);
        Ok(preview)
    }
}
