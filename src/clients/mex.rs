use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::PyDict;
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use whatsapp_rust::Client;

use crate::clients::require_client;

#[pyclass(frozen)]
pub struct MexClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

#[pymethods]
impl MexClient {
    /// Fetch the account's current reachout-timelock state as a dict.
    fn fetch_reachout_timelock<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<PyDict>>(py, locals, async move {
            let state = client
                .mex()
                .fetch_reachout_timelock()
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                let d = PyDict::new(py);
                d.set_item("is_active", state.is_active)?;
                d.set_item("time_enforcement_ends", state.time_enforcement_ends)?;
                Ok(d.unbind())
            })
        })
    }

    /// Fetch the cap on how many new 1:1 conversations this account may start in the current cycle.
    fn fetch_new_chat_message_capping_info<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<PyDict>>(py, locals, async move {
            let info = client
                .mex()
                .fetch_new_chat_message_capping_info()
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                let remaining_quota = info.remaining_quota();
                let d = PyDict::new(py);
                d.set_item("capping_status", info.capping_status.map(|v| format!("{v:?}")))?;
                d.set_item("ote_status", info.ote_status.map(|v| format!("{v:?}")))?;
                d.set_item("mv_status", info.mv_status.map(|v| format!("{v:?}")))?;
                d.set_item("total_quota", info.total_quota)?;
                d.set_item("used_quota", info.used_quota)?;
                d.set_item("remaining_quota", remaining_quota)?;
                d.set_item("cycle_start_timestamp", info.cycle_start_timestamp)?;
                d.set_item("cycle_end_timestamp", info.cycle_end_timestamp)?;
                d.set_item("server_sent_timestamp", info.server_sent_timestamp)?;
                Ok(d.unbind())
            })
        })
    }

    /// Read this account's own username, state, and key (or None if unset).
    fn get_username<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Option<Py<PyDict>>>(py, locals, async move {
            let own = client
                .mex()
                .get_username()
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                own.map(|u| {
                    let d = PyDict::new(py);
                    d.set_item("username", u.username)?;
                    d.set_item("state", u.state)?;
                    d.set_item("key", u.key)?;
                    Ok(d.unbind())
                })
                .transpose()
            })
        })
    }
}
