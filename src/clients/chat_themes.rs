use std::sync::Arc;

use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use wacore::types::chat_theme::ChatTheme;
use whatsapp_rust::Client;

use crate::exceptions::map_wa_error;
use crate::types::{JID, PyJidArg, SendResult};

#[pyclass]
pub struct ChatThemesClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

impl ChatThemesClient {
    fn get_client(&self) -> PyResult<Arc<Client>> {
        self.client_rx.borrow().clone().ok_or_else(|| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Client is not running. Call Tryx.run() or Tryx.run_blocking() first.",
            )
        })
    }
}

#[pymethods]
impl ChatThemesClient {
    /// Set a shared chat theme by `color_scheme_id`.
    #[pyo3(signature = (chat, color_scheme_id=None))]
    fn set<'py>(
        &self,
        py: Python<'py>,
        chat: PyJidArg<'py>,
        color_scheme_id: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let chat_jid = chat.into_whatsapp_jid()?;
        let theme = ChatTheme::new(color_scheme_id, None);
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<SendResult>>(py, locals, async move {
            let result = client
                .chat_themes()
                .set(chat_jid, theme)
                .await
                .map_err(map_wa_error)?;
            Python::attach(|py| {
                let to = Py::new(py, JID::from(result.to))?;
                Py::new(
                    py,
                    SendResult {
                        message_id: result.message_id.into_string(),
                        to,
                    },
                )
            })
        })
    }

    /// Clear the shared theme in a chat.
    fn clear<'py>(&self, py: Python<'py>, chat: PyJidArg<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let chat_jid = chat.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<SendResult>>(py, locals, async move {
            let result = client
                .chat_themes()
                .clear(chat_jid)
                .await
                .map_err(map_wa_error)?;
            Python::attach(|py| {
                let to = Py::new(py, JID::from(result.to))?;
                Py::new(
                    py,
                    SendResult {
                        message_id: result.message_id.into_string(),
                        to,
                    },
                )
            })
        })
    }

    /// Upload an image and set it as the chat's shared wallpaper theme.
    #[pyo3(signature = (chat, image, color_scheme_id=None, dim_level=None))]
    fn set_custom_image<'py>(
        &self,
        py: Python<'py>,
        chat: PyJidArg<'py>,
        image: Vec<u8>,
        color_scheme_id: Option<String>,
        dim_level: Option<f32>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let chat_jid = chat.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<SendResult>>(py, locals, async move {
            let result = client
                .chat_themes()
                .set_custom_image(chat_jid, image, color_scheme_id, dim_level)
                .await
                .map_err(map_wa_error)?;
            Python::attach(|py| {
                let to = Py::new(py, JID::from(result.to))?;
                Py::new(
                    py,
                    SendResult {
                        message_id: result.message_id.into_string(),
                        to,
                    },
                )
            })
        })
    }
}
