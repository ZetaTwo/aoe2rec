use pyo3::prelude::*;

#[pymodule]
mod aoe2rec_py {
    use std::sync::Arc;

    use chrono::{DateTime, Utc};
    use pyo3::exceptions::PyValueError;
    use pyo3::{pyclass, pyfunction, pymethods, Bound, PyAny, PyResult, Python};
    use pythonize::pythonize;

    fn parse(data: &[u8]) -> PyResult<aoe2rec::Savegame> {
        aoe2rec::Savegame::from_slice(data).map_err(|err| PyValueError::new_err(err.to_string()))
    }

    /// The whole rec as dicts and lists, the world in every chapter header included (some
    /// hundred MB as Python objects; `parse_rec_summary` is much smaller).
    #[pyfunction]
    #[pyo3(signature = (data: "bytes") -> "Any")]
    fn parse_rec(py: Python<'_>, data: Vec<u8>) -> PyResult<Bound<'_, PyAny>> {
        Ok(pythonize(py, &parse(&data)?)?)
    }

    /// The summary header (`game_options`, `replay`), the players and every operation.
    #[pyfunction]
    #[pyo3(signature = (data: "bytes") -> "Any")]
    fn parse_rec_summary(py: Python<'_>, data: Vec<u8>) -> PyResult<Bound<'_, PyAny>> {
        Ok(pythonize(py, &parse(&data)?.get_digest())?)
    }

    #[pyclass]
    struct Savegame {
        rec_info: Arc<aoe2rec::Savegame>,
    }
    #[pymethods]
    impl Savegame {
        #[new]
        fn from_bytes(data: Vec<u8>) -> PyResult<Self> {
            let savegame = Arc::new(parse(&data)?);
            Ok(Savegame { rec_info: savegame })
        }
        #[getter]
        fn header(&self) -> Header {
            Header {
                rec_info: self.rec_info.clone(),
            }
        }

        #[getter]
        fn played_at(&self) -> Option<DateTime<Utc>> {
            self.rec_info.played_at()
        }

        #[getter]
        fn is_restored(&self) -> bool {
            self.rec_info.is_restored()
        }

        #[getter]
        fn world_time(&self) -> u32 {
            self.rec_info.world_time()
        }
    }

    #[pyclass]
    struct Header {
        rec_info: Arc<aoe2rec::Savegame>,
    }

    #[pymethods]
    impl Header {
        #[getter]
        fn players(&self) -> Vec<Player> {
            self.rec_info
                .players()
                .iter()
                .enumerate()
                .map(|(index, _)| Player {
                    rec_info: self.rec_info.clone(),
                    index,
                })
                .collect()
        }

        #[getter]
        fn save_version(&self) -> String {
            self.rec_info.header().save_version()
        }

        #[getter]
        fn map_info(&self) -> MapInfo {
            MapInfo {
                rec_info: self.rec_info.clone(),
            }
        }

        #[getter]
        fn game_settings(&self) -> GameSettings {
            GameSettings {
                rec_info: self.rec_info.clone(),
            }
        }
    }

    #[pyclass]
    struct Player {
        rec_info: Arc<aoe2rec::Savegame>,
        index: usize,
    }

    #[pymethods]
    impl Player {
        fn __str__(&self) -> std::string::String {
            self.name()
        }
        fn __repr__(&self) -> std::string::String {
            format!("<Player: {}>", self.__str__())
        }
        #[getter]
        fn name(&self) -> std::string::String {
            self.rec_info.players()[self.index]
                .human_unsanitized_player_name
                .text()
                .into_owned()
        }
    }

    #[pyclass]
    struct MapInfo {
        rec_info: Arc<aoe2rec::Savegame>,
    }

    impl MapInfo {
        fn map(&self) -> &aoe2rec::world::map::RgeMap {
            &self.rec_info.header().world.base_world.map
        }
    }

    #[pymethods]
    impl MapInfo {
        #[getter]
        fn size_x(&self) -> i32 {
            self.map().map_width
        }

        #[getter]
        fn size_y(&self) -> i32 {
            self.map().map_height
        }

        #[getter]
        fn all_visible(&self) -> bool {
            self.map().unencrypted_visible != 0
        }

        #[getter]
        fn fog_of_war(&self) -> bool {
            self.map().unencrypted_fog != 0
        }

        /// The tiles row by row.
        #[getter]
        fn tiles(&self) -> Vec<Tile> {
            self.map()
                .rows
                .iter()
                .flat_map(|row| &row.tiles)
                .map(|t| Tile {
                    terrain_type: t.terrain_kind,
                    terrain_subtype: t.terrain_kind_2,
                    elevation: t.elevation,
                })
                .collect()
        }
    }

    #[pyclass]
    struct Tile {
        #[pyo3(get)]
        terrain_type: u8,
        #[pyo3(get)]
        terrain_subtype: u8,
        #[pyo3(get)]
        elevation: u8,
    }

    #[pyclass]
    struct GameSettings {
        rec_info: Arc<aoe2rec::Savegame>,
    }

    #[pymethods]
    impl GameSettings {
        #[getter]
        fn lobby_name(&self) -> String {
            self.rec_info
                .header()
                .game_options()
                .game_title
                .text()
                .into_owned()
        }
    }
}
