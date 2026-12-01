//! Parse Age of Empires II: DE recorded games (.aoe2record) in JavaScript.
//!
//! The same API as the Python binding (`aoe2rec-py`): `parseRec` and `parseRecSummary`,
//! with the summary classes (`MatchSummary`, `Settings`, `Lobby`,
//! `Player`, `Team`, `Chat`) defined once in `aoe2rec::summary`.

mod utils;

use aoe2rec::summary::MatchSummary;
use aoe2rec::Savegame;
use wasm_bindgen::prelude::*;

fn error(err: Box<dyn std::error::Error>) -> JsError {
    JsError::new(&err.to_string())
}

/// The whole rec as plain objects: every chapter's header (the world, with unit
/// definitions, objects and map) and every operation. Large: about 30 times the rec.
#[wasm_bindgen(js_name = parseRec)]
pub fn parse_rec(data: &[u8]) -> Result<JsValue, JsError> {
    utils::set_panic_hook();
    let savegame = Savegame::from_slice(data).map_err(error)?;
    Ok(serde_wasm_bindgen::to_value(&savegame)?)
}

/// The match summary: settings, players, result and chat, read without the full model.
#[wasm_bindgen(js_name = parseRecSummary)]
pub fn parse_rec_summary(data: &[u8]) -> Result<MatchSummary, JsError> {
    utils::set_panic_hook();
    MatchSummary::from_slice(data).map_err(error)
}
