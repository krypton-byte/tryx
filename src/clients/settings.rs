use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use wacore::appstate::patch_decode::WAPatchName;
use whatsapp_rust::{AppStateResyncMode, AppStateResyncReport as WaAppStateResyncReport, Client};

use crate::clients::require_client;

#[pyclass(frozen)]
pub struct AppStateResyncReport {
    #[pyo3(get)]
    pub synced: Vec<String>,
    #[pyo3(get)]
    pub fatal: Vec<String>,
    #[pyo3(get)]
    pub retryable: Vec<String>,
    #[pyo3(get)]
    pub skipped: Vec<String>,
}

#[pymethods]
impl AppStateResyncReport {
    fn all_synced(&self) -> bool {
        self.fatal.is_empty() && self.retryable.is_empty() && self.skipped.is_empty()
    }
}

impl From<WaAppStateResyncReport> for AppStateResyncReport {
    fn from(value: WaAppStateResyncReport) -> Self {
        Self {
            synced: value.synced.into_iter().map(|n| n.as_str().to_string()).collect(),
            fatal: value.fatal.into_iter().map(|n| n.as_str().to_string()).collect(),
            retryable: value.retryable.into_iter().map(|n| n.as_str().to_string()).collect(),
            skipped: value.skipped.into_iter().map(|n| n.as_str().to_string()).collect(),
        }
    }
}

fn parse_patch_name(name: &str) -> PyResult<WAPatchName> {
    let trimmed = name.trim();
    if trimmed.eq_ignore_ascii_case("critical_block") {
        Ok(WAPatchName::CriticalBlock)
    } else if trimmed.eq_ignore_ascii_case("critical_unblock_low") {
        Ok(WAPatchName::CriticalUnblockLow)
    } else if trimmed.eq_ignore_ascii_case("regular_high") {
        Ok(WAPatchName::RegularHigh)
    } else if trimmed.eq_ignore_ascii_case("regular_low") {
        Ok(WAPatchName::RegularLow)
    } else if trimmed.eq_ignore_ascii_case("regular") {
        Ok(WAPatchName::Regular)
    } else {
        Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
            "unknown app-state collection: {name}; expected one of critical_block, critical_unblock_low, regular_high, regular_low, regular"
        )))
    }
}

fn parse_resync_mode(mode: &str) -> PyResult<AppStateResyncMode> {
    let trimmed = mode.trim();
    if trimmed.eq_ignore_ascii_case("incremental") {
        Ok(AppStateResyncMode::Incremental)
    } else if trimmed.eq_ignore_ascii_case("snapshot") {
        Ok(AppStateResyncMode::Snapshot)
    } else {
        Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "mode must be 'incremental' or 'snapshot'",
        ))
    }
}

#[pyclass(frozen)]
pub struct SettingsClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

#[pymethods]
impl SettingsClient {
    /// Turn outgoing link previews off or on for the whole account via app-state sync.
    fn set_link_previews_disabled<'py>(
        &self,
        py: Python<'py>,
        disabled: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .app_state_settings()
                .set_link_previews_disabled(disabled)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }

    /// Re-sync one or more app-state collections ('incremental' or 'snapshot').
    #[pyo3(signature = (collections, mode="incremental"))]
    fn resync_app_state<'py>(
        &self,
        py: Python<'py>,
        collections: Vec<PyBackedStr>,
        mode: &str,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let patch_names = collections
            .iter()
            .map(|c| parse_patch_name(c))
            .collect::<PyResult<Vec<_>>>()?;
        let resync_mode = parse_resync_mode(mode)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, AppStateResyncReport>(py, locals, async move {
            client
                .resync_app_state(patch_names, resync_mode)
                .await
                .map(AppStateResyncReport::from)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }
}
