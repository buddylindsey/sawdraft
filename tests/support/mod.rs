/// Build authentic legacy fixtures without properties introduced in project v5.
pub fn pre_v5(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(object) => {
            for key in [
                "countertop_color",
                "countertop_visible",
                "square_top_doors",
                "infill",
                "shape",
                "faucet_count",
                "faucet_style",
            ] {
                object.remove(key);
            }
            for child in object.values_mut() {
                pre_v5(child);
            }
        }
        serde_json::Value::Array(items) => {
            for child in items {
                pre_v5(child);
            }
        }
        _ => {}
    }
}
