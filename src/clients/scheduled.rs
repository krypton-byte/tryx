use std::sync::Arc;

use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods, types::PyBytes};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use waproto::whatsapp as wa;
use whatsapp_rust::Client;
use whatsapp_rust::MessageRef;

use crate::events::proto_cache::decode_py_proto;
use crate::exceptions::map_wa_error;
use crate::types::{JID, PyJidArg};

#[pyclass]
pub struct ScheduledSendResult {
    #[pyo3(get)]
    pub message_id: String,
    #[pyo3(get)]
    pub to: Py<JID>,
    #[pyo3(get)]
    pub reveal_key_id: String,
    #[pyo3(get)]
    pub scheduled_at: u64,
    reveal_key: Vec<u8>,
}

#[pymethods]
impl ScheduledSendResult {
    #[getter]
    fn reveal_key<'py>(&self, py: Python<'py>) -> Py<PyBytes> {
        PyBytes::new(py, &self.reveal_key).unbind()
    }
}

#[pyclass]
pub struct ScheduledClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

impl ScheduledClient {
    fn get_client(&self) -> PyResult<Arc<Client>> {
        self.client_rx.borrow().clone().ok_or_else(|| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Client is not running. Call Tryx.run() or Tryx.run_blocking() first.",
            )
        })
    }

    fn schedule_wa_message<'py>(
        &self,
        py: Python<'py>,
        to: whatsapp_rust::Jid,
        message: wa::Message,
        send_at: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<ScheduledSendResult>>(py, locals, async move {
            let mut prepared = client
                .scheduled()
                .prepare(to, message, send_at)
                .map_err(map_wa_error)?;
            let reveal_key_id = prepared.reveal_key_id().to_string();
            let scheduled_at = prepared.scheduled_at();
            let reveal_key = prepared.reveal_key().as_bytes().to_vec();
            let sent = prepared.publish().await.map_err(map_wa_error)?;
            Python::attach(|py| {
                let to_py = Py::new(py, JID::from(sent.send.to))?;
                Py::new(
                    py,
                    ScheduledSendResult {
                        message_id: sent.send.message_id.into_string(),
                        to: to_py,
                        reveal_key_id,
                        scheduled_at,
                        reveal_key,
                    },
                )
            })
        })
    }
}

#[pymethods]
impl ScheduledClient {
    /// Schedule a plain text message to be revealed at `send_at` (Unix seconds).
    fn schedule_text<'py>(
        &self,
        py: Python<'py>,
        to: PyJidArg<'py>,
        text: String,
        send_at: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut msg = wa::Message::default();
        msg.conversation = Some(text);
        self.schedule_wa_message(py, to.into_whatsapp_jid()?, msg, send_at)
    }

    /// Schedule an arbitrary protobuf `Message` to be revealed at `send_at` (Unix seconds).
    fn schedule_message<'py>(
        &self,
        py: Python<'py>,
        to: PyJidArg<'py>,
        message: Py<PyAny>,
        send_at: u64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let proto: wa::Message = decode_py_proto(py, &message)?;
        self.schedule_wa_message(py, to.into_whatsapp_jid()?, proto, send_at)
    }

    /// Cancel a previously scheduled message.
    fn unschedule<'py>(
        &self,
        py: Python<'py>,
        chat: PyJidArg<'py>,
        message_id: String,
        reveal_key_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let chat_jid = chat.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            let msg_id = whatsapp_rust::MessageId::new(&message_id)
                .map_err(map_wa_error)?;
            let msg_ref = MessageRef::new(&chat_jid, msg_id, None, true)
                .map_err(map_wa_error)?;
            client
                .scheduled()
                .unschedule(&msg_ref, reveal_key_id.as_str())
                .await
                .map_err(map_wa_error)?;
            Ok(())
        })
    }
}
