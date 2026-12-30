use std::sync::Arc;

use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use waproto::whatsapp::Message as WhatsappMessage;
use whatsapp_rust::Client;

use crate::types::JID;
use crate::wacore::iq::newsletter::{NewsletterAdminInfo, NewsletterFollower, NewsletterMessage, NewsletterMetadata};

#[pyclass]
pub struct NewsletterClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

impl NewsletterClient {
    pub fn new(client_rx: watch::Receiver<Option<Arc<Client>>>) -> Self {
        Self { client_rx }
    }

}

#[pymethods]
impl NewsletterClient {
    fn get_admin_info<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        future_into_py_with_locals::<_, Py<NewsletterAdminInfo>>(py, locals, async move {
            let value = client.newsletter().get_admin_info(&jid_value).await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| Py::new(py, NewsletterAdminInfo::from_inner(py, value)?))
        })
    }

    /// Admin capability names the account holds on one channel.
    fn get_admin_capabilities<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        future_into_py_with_locals(py, locals, async move {
            client.newsletter().get_admin_capabilities(&jid_value).await
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    /// Admin capabilities for every channel the account administers.
    fn list_admin_capabilities<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            let values = client.newsletter().list_admin_capabilities().await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                use pyo3::types::PyDictMethods;
                let dict = pyo3::types::PyDict::new(py);
                for (jid, caps) in values {
                    dict.set_item(Py::new(py, JID::from(jid))?, caps)?;
                }
                Ok(dict.unbind())
            })
        })
    }

    fn get_followers<'py>(&self, py: Python<'py>, jid: Py<JID>, count: u32) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        future_into_py_with_locals::<_, Vec<Py<NewsletterFollower>>>(py, locals, async move {
            let values = client.newsletter().get_followers(&jid_value, count).await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| values.into_iter().map(|v| Py::new(py, NewsletterFollower::from_inner(py, v)?)).collect())
        })
    }
    fn list_subscribed<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals::<_, Vec<Py<NewsletterMetadata>>>(py, locals, async move {
            let result = client
                .newsletter()
                .list_subscribed()
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                result
                    .into_iter()
                    .map(|item| {
                        let py_item = NewsletterMetadata::from_inner(py, item)?;
                        Py::new(py, py_item)
                    })
                    .collect::<PyResult<Vec<_>>>()
            })
        })
    }

    fn get_metadata<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        future_into_py_with_locals::<_, Py<NewsletterMetadata>>(py, locals, async move {
            let result = client
                .newsletter()
                .get_metadata(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                let py_item = NewsletterMetadata::from_inner(py, result)?;
                Py::new(py, py_item)
            })
        })
    }

    fn get_metadata_by_invite<'py>(
        &self,
        py: Python<'py>,
        invite_code: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals::<_, Py<NewsletterMetadata>>(py, locals, async move {
            let result = client
                .newsletter()
                .get_metadata_by_invite(invite_code.as_str())
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                let py_item = NewsletterMetadata::from_inner(py, result)?;
                Py::new(py, py_item)
            })
        })
    }

    #[pyo3(signature = (name, description=None))]
    fn create<'py>(
        &self,
        py: Python<'py>,
        name: String,
        description: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if name.trim().is_empty() {
            return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                "name cannot be empty",
            ));
        }

        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals::<_, Py<NewsletterMetadata>>(py, locals, async move {
            let result = client
                .newsletter()
                .create(name.as_str(), description.as_deref())
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                let py_item = NewsletterMetadata::from_inner(py, result)?;
                Py::new(py, py_item)
            })
        })
    }

    fn join<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals::<_, Py<NewsletterMetadata>>(py, locals, async move {
            let result = client
                .newsletter()
                .join(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                let py_item = NewsletterMetadata::from_inner(py, result)?;
                Py::new(py, py_item)
            })
        })
    }

    fn leave<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals(py, locals, async move {
            client
                .newsletter()
                .leave(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    #[pyo3(signature = (jid, name=None, description=None))]
    fn update<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        name: Option<String>,
        description: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if name.is_none() && description.is_none() {
            return Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
                "at least one of name or description must be provided",
            ));
        }

        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals::<_, Py<NewsletterMetadata>>(py, locals, async move {
            let result = client
                .newsletter()
                .update(&jid_value, name.as_deref(), description.as_deref())
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                let py_item = NewsletterMetadata::from_inner(py, result)?;
                Py::new(py, py_item)
            })
        })
    }

    fn subscribe_live_updates<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals::<_, u64>(py, locals, async move {
            client
                .newsletter()
                .subscribe_live_updates(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    fn send_message<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        message: Py<PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let message_value: WhatsappMessage = crate::events::proto_cache::decode_py_proto(py, &message)?;

        future_into_py_with_locals::<_, String>(py, locals, async move {
            client
                .send_message(jid_value, message_value)
                .await
                .map(|result| result.message_id.into_string())
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    fn send_reaction<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        server_id: u64,
        reaction: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals(py, locals, async move {
            client
                .newsletter()
                .send_reaction_raw(&jid_value, server_id, reaction.as_str())
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn set_follower_mute<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        muted: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals(py, locals, async move {
            client
                .newsletter()
                .set_follower_mute(&jid_value, muted)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn set_admin_mute<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        muted: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals(py, locals, async move {
            client
                .newsletter()
                .set_admin_mute(&jid_value, muted)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn edit_message<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        message_id: String,
        message: Py<PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let message_value: WhatsappMessage = crate::events::proto_cache::decode_py_proto(py, &message)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .newsletter()
                .edit_message_raw(&jid_value, message_id, message_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn revoke_message<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        message_id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals(py, locals, async move {
            client
                .newsletter()
                .revoke_message_raw(&jid_value, message_id)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    #[pyo3(signature = (jid, count, before=None))]
    fn get_messages<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        count: u32,
        before: Option<u64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();

        future_into_py_with_locals::<_, Vec<Py<NewsletterMessage>>>(py, locals, async move {
            let result = client
                .newsletter()
                .get_messages(&jid_value, count, before)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Python::attach(|py| {
                result
                    .into_iter()
                    .map(|item| {
                        let py_item = NewsletterMessage::from_inner(py, item)?;
                        Py::new(py, py_item)
                    })
                    .collect::<PyResult<Vec<_>>>()
            })
        })
    }
}
