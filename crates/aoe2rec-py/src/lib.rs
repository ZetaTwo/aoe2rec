use pyo3::prelude::*;

/// Parse Age of Empires II: DE recorded games (.aoe2record).
#[pymodule]
mod aoe2rec_py {
    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pythonize::pythonize;

    #[pymodule_export]
    use aoe2rec::summary::{Chat, Lobby, MatchSummary, Player, Settings, Team};

    fn error(err: Box<dyn std::error::Error>) -> PyErr {
        PyValueError::new_err(err.to_string())
    }

    /// The whole rec as dicts and lists: every chapter's header (the world, with unit
    /// definitions, objects and map) and every operation. Large: about 30 times the rec.
    #[pyfunction]
    #[pyo3(signature = (data: "bytes") -> "dict[str, typing.Any]")]
    fn parse_rec<'py>(py: Python<'py>, data: &[u8]) -> PyResult<Bound<'py, PyAny>> {
        let savegame = aoe2rec::Savegame::from_slice(data).map_err(error)?;
        Ok(pythonize(py, &savegame)?)
    }

    /// The match summary: settings, players, result and chat, read without the full model.
    #[pyfunction]
    fn parse_rec_summary(data: &[u8]) -> PyResult<MatchSummary> {
        MatchSummary::from_slice(data).map_err(error)
    }
}
