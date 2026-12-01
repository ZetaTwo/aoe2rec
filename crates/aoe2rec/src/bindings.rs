//! The methods the summary classes get in Python (`python` feature) and JavaScript (`js`
//! feature), besides their field getters.

#[cfg(feature = "python")]
mod python {
    use crate::summary::{Chat, Lobby, MatchSummary, Player, Settings, Team};
    use pyo3::prelude::*;

    macro_rules! methods {
        ($($class:ident),*) => {$(
            #[pymethods]
            impl $class {
                fn __repr__(&self) -> String {
                    format!("{self:?}")
                }

                /// The value as dicts and lists.
                fn to_dict<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                    Ok(pythonize::pythonize(py, self)?)
                }
            }
        )*};
    }

    methods!(MatchSummary, Settings, Lobby, Player, Team, Chat);
}

#[cfg(feature = "js")]
mod js {
    use crate::summary::{Chat, Lobby, MatchSummary, Player, Settings, Team};
    use wasm_bindgen::prelude::*;

    macro_rules! methods {
        ($($class:ident),*) => {$(
            #[wasm_bindgen]
            impl $class {
                /// The value as plain objects (what `JSON.stringify` uses).
                #[wasm_bindgen(js_name = toJSON)]
                pub fn to_json(&self) -> Result<JsValue, JsError> {
                    Ok(serde_wasm_bindgen::to_value(self)?)
                }
            }
        )*};
    }

    methods!(MatchSummary, Settings, Lobby, Player, Team, Chat);
}
