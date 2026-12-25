use std::sync::Arc;
use std::time::Duration;

use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use pyo3::types::{PyDict, PyDictMethods};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use whatsapp_rust::Client;

use crate::types::JID;
use crate::wacore::node::Node;

#[pyclass]
pub struct AdvancedClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

impl AdvancedClient {
    fn get_client(&self) -> PyResult<Arc<Client>> {
        self.client_rx
            .borrow()
            .clone()
            .ok_or_else(|| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>("Client is not running. Call Tryx.run() or Tryx.run_blocking() first."))
    }

    fn stats_dict(py: Python<'_>, stats: whatsapp_rust::StatsSnapshot) -> PyResult<Py<PyDict>> {
        let dict = PyDict::new(py);
        dict.set_item("bytes_sent", stats.bytes_sent)?;
        dict.set_item("bytes_received", stats.bytes_received)?;
        dict.set_item("frames_sent", stats.frames_sent)?;
        dict.set_item("frames_received", stats.frames_received)?;
        dict.set_item("messages_sent", stats.messages_sent)?;
        dict.set_item("messages_received", stats.messages_received)?;
        dict.set_item("events_dropped", stats.events_dropped)?;
        dict.set_item("reconnects", stats.reconnects)?;
        dict.set_item("reconnect_errors", stats.reconnect_errors)?;
        dict.set_item("resends_throttled", stats.resends_throttled)?;
        dict.set_item("last_data_received_ms", stats.last_data_received_ms)?;
        Ok(dict.unbind())
    }
}

#[pymethods]
impl AdvancedClient {
    fn is_logged_in(&self) -> PyResult<bool> {
        Ok(self.get_client()?.is_logged_in())
    }

    fn get_push_name(&self) -> PyResult<String> {
        Ok(self.get_client()?.push_name())
    }

    fn get_pn<'py>(&self, py: Python<'py>) -> PyResult<Option<Py<JID>>> {
        self.get_client()?
            .pn()
            .map(|jid| Py::new(py, JID::from(jid)))
            .transpose()
    }

    fn get_lid<'py>(&self, py: Python<'py>) -> PyResult<Option<Py<JID>>> {
        self.get_client()?
            .lid()
            .map(|jid| Py::new(py, JID::from(jid)))
            .transpose()
    }

    fn stats<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let stats = self.get_client()?.stats();
        Ok(Self::stats_dict(py, stats)?.into_bound(py).into_any())
    }

    fn memory_report_text<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, String>(py, locals, async move {
            Ok(client.memory_report().await.to_string())
        })
    }

    fn resource_report_text<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, String>(py, locals, async move {
            Ok(client.resource_report().await.to_string())
        })
    }

    fn wait_for_socket_ready<'py>(&self, py: Python<'py>, timeout_seconds: f64) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .wait_for_socket_ready(Duration::from_secs_f64(timeout_seconds))
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyTimeoutError, _>(e.to_string()))?;
            Ok(())
        })
    }

    fn wait_for_session_ready<'py>(&self, py: Python<'py>, timeout_seconds: f64) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .wait_for_session_ready(Duration::from_secs_f64(timeout_seconds))
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyTimeoutError, _>(e.to_string()))?;
            Ok(())
        })
    }

    fn wait_for_startup_sync<'py>(&self, py: Python<'py>, timeout_seconds: f64) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .wait_for_startup_sync(Duration::from_secs_f64(timeout_seconds))
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyTimeoutError, _>(e.to_string()))?;
            Ok(())
        })
    }

    fn flush_pending_signal_state<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .flush_pending_signal_state()
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Ok(())
        })
    }

    fn send_raw_bytes<'py>(&self, py: Python<'py>, plaintext: Vec<u8>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .send_raw_bytes(plaintext)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Ok(())
        })
    }

    fn send_node<'py>(&self, py: Python<'py>, node: Py<Node>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let node_value = node.bind(py).borrow().to_node_builder(py).build();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .send_node(node_value)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Ok(())
        })
    }

    fn set_force_active_delivery_receipts(&self, active: bool) -> PyResult<()> {
        self.get_client()?.set_force_active_delivery_receipts(active);
        Ok(())
    }

    fn auto_reconnect_enabled(&self) -> PyResult<bool> {
        Ok(self.get_client()?.auto_reconnect_enabled())
    }

    fn set_auto_reconnect(&self, enabled: bool) -> PyResult<()> {
        self.get_client()?.set_auto_reconnect(enabled);
        Ok(())
    }

    fn skip_history_sync_enabled(&self) -> PyResult<bool> {
        Ok(self.get_client()?.skip_history_sync_enabled())
    }

    fn set_skip_history_sync(&self, enabled: bool) -> PyResult<()> {
        self.get_client()?.set_skip_history_sync(enabled);
        Ok(())
    }

    fn ab_props_fetch_enabled(&self) -> PyResult<bool> {
        Ok(self.get_client()?.ab_props_fetch_enabled())
    }

    fn set_ab_props_fetch(&self, enabled: bool) -> PyResult<()> {
        self.get_client()?.set_ab_props_fetch(enabled);
        Ok(())
    }

    fn presence_policy(&self) -> PyResult<&'static str> {
        Ok(match self.get_client()?.presence_policy() {
            whatsapp_rust::features::PresencePolicy::Automatic => "automatic",
            whatsapp_rust::features::PresencePolicy::Manual => "manual",
            _ => "automatic",
        })
    }

    fn set_presence_policy(&self, policy: &str) -> PyResult<()> {
        let parsed = crate::clients::parse_presence_policy(policy)?;
        self.get_client()?.set_presence_policy(parsed);
        Ok(())
    }

    fn wanted_pre_key_count(&self) -> PyResult<usize> {
        Ok(self.get_client()?.wanted_pre_key_count())
    }

    fn set_wanted_pre_key_count(&self, count: usize) -> PyResult<()> {
        self.get_client()?.set_wanted_pre_key_count(count);
        Ok(())
    }

    fn set_resend_rate_limit(&self, burst: u32, refill_per_min: u32) -> PyResult<()> {
        self.get_client()?.set_resend_rate_limit(burst, refill_per_min);
        Ok(())
    }

    fn reconnect_immediately<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client.reconnect_immediately().await;
            Ok(())
        })
    }

    #[pyo3(signature = (phone_number, custom_code=None, show_push_notification=true, display_os=None))]
    fn pair_with_code<'py>(
        &self,
        py: Python<'py>,
        phone_number: String,
        custom_code: Option<String>,
        show_push_notification: bool,
        display_os: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        let options = whatsapp_rust::pair_code::PairCodeOptions {
            phone_number,
            show_push_notification,
            custom_code,
            platform_id: None,
            display_os,
        };
        future_into_py_with_locals::<_, String>(py, locals, async move {
            client
                .pair_with_code(options)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }

    fn logout<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            let _ = client.logout().await;
            Ok(())
        })
    }

    fn shutdown<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            let _ = client.shutdown().await;
            Ok(())
        })
    }

    #[pyo3(signature = (history_from_timestamp=None, history_duration_days=None))]
    fn request_full_history_sync<'py>(
        &self,
        py: Python<'py>,
        history_from_timestamp: Option<u64>,
        history_duration_days: Option<u32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, String>(py, locals, async move {
            let req_id = client
                .request_full_history_sync(history_from_timestamp, history_duration_days)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(req_id.into_string())
        })
    }

    fn fetch_message_history<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        oldest_msg_id: String,
        oldest_msg_from_me: bool,
        oldest_msg_timestamp_ms: i64,
        count: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let chat_jid_val = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, String>(py, locals, async move {
            client
                .fetch_message_history(
                    &chat_jid_val,
                    oldest_msg_id.as_str(),
                    oldest_msg_from_me,
                    oldest_msg_timestamp_ms,
                    count,
                )
                .await
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    fn request_syncd_snapshot_recovery<'py>(
        &self,
        py: Python<'py>,
        collection: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, String>(py, locals, async move {
            client
                .request_syncd_snapshot_recovery(collection.as_str())
                .await
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    fn send_pdo_placeholder_resend_request<'py>(
        &self,
        py: Python<'py>,
        event: Py<crate::events::types::EvMessage>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let info = Arc::clone(&event.bind(py).borrow().inner_message_info);
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .send_pdo_placeholder_resend_request(&info)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }
}
