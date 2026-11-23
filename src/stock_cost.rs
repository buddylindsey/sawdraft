//! Shared whole-stock purchasing arithmetic, independent of packing and allocation.
use crate::model::{Material, PriceUnit, Stock};

pub(crate) struct StockPurchase {
    pub purchase_quantity: u32,
    pub physical_pieces: u64,
    pub billed_quantity: f64,
    pub purchase_cost_cents: Option<i64>,
}
pub(crate) fn purchase(stock: &Stock, material: &Material, required: u32) -> StockPurchase {
    let discrete = matches!(
        stock.price_unit,
        PriceUnit::Each | PriceUnit::Pair | PriceUnit::Set | PriceUnit::Package
    );
    let purchase_quantity = if discrete {
        required.div_ceil(stock.package_quantity.max(1))
    } else {
        required
    };
    let physical_pieces = if discrete {
        u64::from(purchase_quantity) * u64::from(stock.package_quantity.max(1))
    } else {
        u64::from(required)
    };
    let billed_quantity = match stock.price_unit {
        PriceUnit::BoardFoot => {
            f64::from(required)
                * stock.width.inches()
                * stock.length.inches()
                * material.rough_thickness.max(material.thickness).inches()
                / 144.
        }
        PriceUnit::LinearFoot => f64::from(required) * stock.length.inches() / 12.,
        _ => f64::from(purchase_quantity),
    };
    let purchase_cost_cents = if required == 0 {
        Some(0)
    } else {
        stock.price_cents.and_then(|price| {
            let amount = price as f64 * billed_quantity;
            (amount.is_finite() && amount >= 0. && amount < i64::MAX as f64)
                .then(|| amount.round() as i64)
        })
    };
    StockPurchase {
        purchase_quantity,
        physical_pieces,
        billed_quantity,
        purchase_cost_cents,
    }
}
