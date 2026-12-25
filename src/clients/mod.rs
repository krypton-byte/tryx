use std::sync::Arc;

use pyo3::PyErr;
use pyo3::PyResult;
use tokio::sync::watch;
use whatsapp_rust::Client;
use whatsapp_rust::features::PresencePolicy;

pub mod tryx;
pub mod event_callbacks;
pub mod tryx_client;
pub mod contacts;
pub mod chat_actions;
pub mod community;
pub mod newsletter;
pub mod status;
pub mod groups;
pub mod profile;
pub mod blocking;
pub mod polls;
pub mod chatstate;
pub mod presence;
pub mod privacy;
pub mod advanced;
pub mod labels;
pub mod comments;
pub mod events;
pub mod voip;
pub mod settings;
pub mod mex;
pub mod bots;
pub mod business;
pub mod scheduled;
pub mod chat_themes;
pub mod assignments;
pub mod quick_replies;

/// Returns the running `Arc<Client>` or a consistent `RuntimeError` if `Tryx` has not started.
#[inline]
pub(crate) fn require_client(
    client_rx: &watch::Receiver<Option<Arc<Client>>>,
) -> PyResult<Arc<Client>> {
    client_rx.borrow().clone().ok_or_else(|| {
        PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
            "Client is not running. Call Tryx.run() or Tryx.run_blocking() first.",
        )
    })
}

/// Parses a presence policy string (`"automatic"` / `"auto"` / `"manual"`) without heap allocation.
#[inline]
pub(crate) fn parse_presence_policy(policy: &str) -> PyResult<PresencePolicy> {
    let trimmed = policy.trim();
    if trimmed.eq_ignore_ascii_case("automatic") || trimmed.eq_ignore_ascii_case("auto") {
        Ok(PresencePolicy::Automatic)
    } else if trimmed.eq_ignore_ascii_case("manual") {
        Ok(PresencePolicy::Manual)
    } else {
        Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "presence_policy must be 'automatic' or 'manual'",
        ))
    }
}
