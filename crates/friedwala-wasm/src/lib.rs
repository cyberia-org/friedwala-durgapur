use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn menu_json(category: &str) -> String {
    friedwala_core::menu_json(category)
}

#[wasm_bindgen]
pub fn order_total(ids_csv: &str) -> u32 {
    friedwala_core::order_total(ids_csv)
}

#[wasm_bindgen]
pub fn address() -> String {
    friedwala_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn phone() -> String {
    friedwala_core::PHONE.to_string()
}
