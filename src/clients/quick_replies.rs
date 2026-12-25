use std::sync::Arc;

use pyo3::{Bound, PyAny, PyResult, Python, pyclass, pymethods};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use whatsapp_rust::Client;

use crate::clients::require_client;
use crate::exceptions::map_wa_error;

#[pyclass(frozen)]
pub struct QuickRepliesClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

#[pymethods]
impl QuickRepliesClient {
    #[pyo3(signature = (id, shortcut, message, keywords=vec![], count=0))]
    fn set_quick_reply<'py>(
        &self,
        py: Python<'py>,
        id: String,
        shortcut: String,
        message: String,
        keywords: Vec<String>,
        count: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .quick_replies()
                .set_quick_reply(
                    id.as_str(),
                    shortcut.as_str(),
                    message.as_str(),
                    keywords,
                    count,
                )
                .await
                .map_err(map_wa_error)?;
            Ok(())
        })
    }

    fn delete_quick_reply<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .quick_replies()
                .delete_quick_reply(id.as_str())
                .await
                .map_err(map_wa_error)?;
            Ok(())
        })
    }
}
