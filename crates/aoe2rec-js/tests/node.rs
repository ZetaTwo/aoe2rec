//! The bindings on the repo's recs, in Node: `wasm-pack test --node`.

#![cfg(target_arch = "wasm32")]

use aoe2rec_js::{parse_rec, parse_rec_summary};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::*;

const RECS: [&[u8]; 2] = [
    include_bytes!("../../aoe2rec/beargwyn_vs_kamlesh.aoe2record"),
    include_bytes!("../../aoe2rec/Fallingstar_vs_Eden_multichapter.aoe2record"),
];

#[wasm_bindgen_test]
fn it_converts_whole_recs() {
    // Fails if an integer in the model does not fit a JavaScript number.
    for rec in RECS {
        let value = parse_rec(rec).map_err(JsValue::from).unwrap();
        assert!(value.is_object());
    }
}

#[wasm_bindgen_test]
fn it_summarizes_recs() {
    for rec in RECS {
        let summary = parse_rec_summary(rec).map_err(JsValue::from).unwrap();
        assert_eq!(summary.players.len(), 2);
    }
}
