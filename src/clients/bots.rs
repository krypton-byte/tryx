use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use whatsapp_rust::Client;

use crate::clients::require_client;

#[pyclass(frozen)]
pub struct BotsClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

#[pymethods]
impl BotsClient {
    /// Fetch the first-party AI bot directory as a structured dict.
    fn list<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<PyDict>>(py, locals, async move {
            let list = client
                .bots()
                .list()
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                let root = PyDict::new(py);
                root.set_item("version", format!("{:?}", list.version))?;
                root.set_item("bhash", list.bhash)?;
                if let Some(def) = list.default_bot {
                    let d = PyDict::new(py);
                    d.set_item("jid", def.jid.to_string())?;
                    d.set_item("persona_id", def.persona_id)?;
                    root.set_item("default_bot", d)?;
                } else {
                    root.set_item("default_bot", py.None())?;
                }
                let sections = list
                    .sections
                    .into_iter()
                    .map(|sec| -> PyResult<Bound<'_, PyDict>> {
                        let s = PyDict::new(py);
                        s.set_item("name", sec.name)?;
                        s.set_item("section_type", sec.section_type.as_str())?;
                        s.set_item("display_type", sec.display_type.map(|v| format!("{v:?}")))?;
                        let bots = sec
                            .bots
                            .into_iter()
                            .map(|entry| -> PyResult<Bound<'_, PyDict>> {
                                let b = PyDict::new(py);
                                b.set_item("jid", entry.jid.to_string())?;
                                b.set_item("persona_id", entry.persona_id)?;
                                b.set_item("card_title", entry.card_title)?;
                                b.set_item("count", entry.count)?;
                                Ok(b)
                            })
                            .collect::<PyResult<Vec<_>>>()?;
                        s.set_item("bots", PyList::new(py, bots)?)?;
                        Ok(s)
                    })
                    .collect::<PyResult<Vec<_>>>()?;
                root.set_item("sections", PyList::new(py, sections)?)?;
                Ok(root.unbind())
            })
        })
    }

    /// Fetch the Muse / Hatch AI bot profile from AB props, if configured.
    fn hatch_profile<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Option<Py<PyDict>>>(py, locals, async move {
            let Some(profile) = client.bots().hatch_profile().await else {
                return Ok(None);
            };
            Python::attach(|py| {
                let d = PyDict::new(py);
                d.set_item("name", profile.name)?;
                d.set_item("profile_thumb", profile.profile_thumb)?;
                Ok(Some(d.unbind()))
            })
        })
    }
}
